//! Generate the original ZenPad icon and embed a Windows icon resource.
//! No external crates or downloaded artwork.
use std::{env, fs, io, path::{Path, PathBuf}, process::Command};

fn rounded(x:f32,y:f32,l:f32,t:f32,r:f32,b:f32,rad:f32)->bool {
    let cx=x.clamp(l+rad,r-rad); let cy=y.clamp(t+rad,b-rad);
    (x-cx).powi(2)+(y-cy).powi(2)<=rad*rad
}
fn stroke(x:f32,y:f32,a:(f32,f32),b:(f32,f32),width:f32)->bool{
    let (dx,dy)=(b.0-a.0,b.1-a.1);
    let k=(((x-a.0)*dx+(y-a.1)*dy)/(dx*dx+dy*dy)).clamp(0.0,1.0);
    (x-a.0-k*dx).powi(2)+(y-a.1-k*dy).powi(2)<=width*width/4.0
}
fn sample(x:f32,y:f32)->[u8;4]{
    let mut c=[0,0,0,0];
    if rounded(x,y,37.,25.,219.,243.,24.){c=[22,59,105,255];}
    if rounded(x,y,24.,14.,206.,232.,24.){
        let t=((y-14.)/218.).clamp(0.,1.);
        c=[(87.-52.*t)as u8,(200.-79.*t)as u8,(247.-40.*t)as u8,255];
        if rounded(x,y,48.,14.,59.,232.,5.){c=[155,216,247,255];}
        if stroke(x,y,(83.,83.),(164.,83.),20.)||stroke(x,y,(164.,83.),(82.,168.),20.)||stroke(x,y,(82.,168.),(165.,168.),20.){c=[255,255,255,255];}
        if stroke(x,y,(83.,193.),(142.,193.),9.){c=[196,235,255,255];}
    }
    if [48.,111.,174.].iter().any(|t|rounded(x,y,13.,*t,46.,*t+12.,6.)){c=[228,247,255,255];}
    c
}
fn pixel(x:u32,y:u32,size:u32)->[u8;4]{
    let mut sum=[0u32;4];
    for j in 0..4 {for i in 0..4 {
        let p=sample((x as f32+(i as f32+0.5)/4.)*256./size as f32,(y as f32+(j as f32+0.5)/4.)*256./size as f32);
        let a=p[3]as u32; sum[3]+=a;
        for k in 0..3{sum[k]+=p[k]as u32*a;}
    }}
    if sum[3]==0{return [0;4];}
    [(sum[0]/sum[3])as u8,(sum[1]/sum[3])as u8,(sum[2]/sum[3])as u8,(sum[3]/16)as u8]
}
fn u16le(out:&mut Vec<u8>,n:u16){out.extend(n.to_le_bytes());}
fn u32le(out:&mut Vec<u8>,n:u32){out.extend(n.to_le_bytes());}
fn dib(n:u32)->Vec<u8>{
    let mask_stride=((n+31)/32)*4;
    let mut out=Vec::new();
    for v in [40,n,n*2]{u32le(&mut out,v);}
    u16le(&mut out,1);u16le(&mut out,32);
    for v in [0,n*n*4+mask_stride*n,0,0,0,0]{u32le(&mut out,v);}
    let mut mask=vec![0u8;(mask_stride*n)as usize];
    for y in (0..n).rev(){for x in 0..n{
        let [r,g,b,a]=pixel(x,y,n);out.extend([b,g,r,a]);
        if a==0{mask[((n-1-y)*mask_stride+x/8)as usize]|=0x80>>(x%8);}
    }}
    out.extend(mask);out
}
fn icon()->Vec<u8>{
    let sizes=[16u32,24,32,48,64,128,256];
    let images:Vec<_>=sizes.iter().map(|&n|dib(n)).collect();
    let mut out=Vec::new();u16le(&mut out,0);u16le(&mut out,1);u16le(&mut out,sizes.len()as u16);
    let mut offset=6+16*sizes.len()as u32;
    for (&n,img) in sizes.iter().zip(&images){
        out.extend([n as u8,n as u8,0,0]);u16le(&mut out,1);u16le(&mut out,32);
        u32le(&mut out,img.len()as u32);u32le(&mut out,offset);offset+=img.len()as u32;
    }
    for img in images{out.extend(img);}
    out
}
fn resource_compiler()->Option<PathBuf>{
    if let Some(bin)=env::var_os("WindowsSdkVerBinPath"){
        let p=PathBuf::from(bin).join("x64").join("rc.exe");if p.is_file(){return Some(p);}
    }
    if let Some(pf)=env::var_os("ProgramFiles(x86)"){
        let dir=PathBuf::from(pf).join("Windows Kits").join("10").join("bin");
        let mut versions:Vec<_>=fs::read_dir(dir).ok().into_iter().flatten().filter_map(Result::ok).map(|x|x.path()).collect();
        versions.sort();
        for v in versions.into_iter().rev(){let p=v.join("x64").join("rc.exe");if p.is_file(){return Some(p);}}
    }
    Command::new("where.exe").arg("rc.exe").output().ok().filter(|o|o.status.success())
        .and_then(|o|String::from_utf8(o.stdout).ok()).and_then(|s|s.lines().next().map(PathBuf::from))
}
fn embed(out:&Path)->io::Result<()>{
    let ico=out.join("ZenPad.ico");fs::write(&ico,icon())?;
    let rc=out.join("ZenPad.rc");let res=out.join("ZenPad.res");
    let icon_path=ico.to_string_lossy().replace('\\',"/");
    fs::write(&rc,format!("101 ICON \"{icon_path}\"\n"))?;
    let compiler=resource_compiler().ok_or_else(||io::Error::new(io::ErrorKind::NotFound,"Windows SDK resource compiler rc.exe not found"))?;
    let status=Command::new(compiler).arg("/nologo").arg("/fo").arg(&res).arg(&rc).status()?;
    if !status.success(){return Err(io::Error::other("Icon resource compilation failed"));}
    println!("cargo:rustc-link-arg-bin=zenpad={}",res.display());Ok(())
}
fn main(){
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/ZenPad.svg");
    if env::var("CARGO_CFG_TARGET_OS").as_deref()==Ok("windows"){
        let out=PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
        embed(&out).expect("embed ZenPad Windows icon");
    }
}
