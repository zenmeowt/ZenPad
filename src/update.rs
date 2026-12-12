//! Explicitly authorized updates from the public ZenPad repository.
//! No document data is passed to the network or helper processes.
use std::{io,path::{Path,PathBuf},process::{Command,Stdio},os::windows::{process::CommandExt,fs::MetadataExt},sync::Mutex,time::{Duration,SystemTime}};
const ROOT:&str="https://github.com/zenmeowt/ZenPad/releases";
#[derive(Clone)]pub struct Release{pub tag:String,pub notes:String}
pub enum Event{Available(Release),Current,Failed(String),Ready(PathBuf)}
static STATE:Mutex<(bool,Option<Event>)>=Mutex::new((false,None));
fn ps()->io::Result<Command>{
    let root=std::env::var_os("SystemRoot").ok_or_else(||io::Error::other("Windows system directory unavailable"))?;
    let mut c=Command::new(PathBuf::from(root).join("System32\\WindowsPowerShell\\v1.0\\powershell.exe"));
    c.args(["-NoLogo","-NoProfile","-NonInteractive"]).creation_flags(0x08000000);Ok(c)
}
fn version(tag:&str)->Option<(u32,u32,u32)>{
    let mut p=tag.strip_prefix('v').unwrap_or(tag).split('.');
    let mut part=||{let s=p.next()?;if s.is_empty()||!s.bytes().all(|b|b.is_ascii_digit())||s.len()>9{return None;}s.parse().ok()};
    let v=(part()?,part()?,part()?);if p.next().is_some(){None}else{Some(v)}
}
// The cache owns only versioned directories created by fetch(), and the
// two named files inside them. Never recursively delete user data.
const INSTALLER:&str="ZenPad-Setup-x64.exe";
const CHECKSUM:&str="SHA256SUMS.txt";
const STALE_AFTER:Duration=Duration::from_secs(24*60*60);
fn cache_root(create:bool)->io::Result<PathBuf>{
    let data=std::env::var_os("LOCALAPPDATA").filter(|p|!p.is_empty()).map(PathBuf::from).ok_or_else(||io::Error::other("LocalAppData unavailable"))?;
    if !data.is_absolute(){return Err(io::Error::other("Invalid LocalAppData path"));}
    let base=data.join("ZenPad");let root=base.join("updates");
    for p in [&base,&root]{
        if create{
            match std::fs::create_dir(p){Ok(())=>{},Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(e)}
        }
        if !plain_directory(p)?{return Err(io::Error::other("Update cache directory is not an ordinary directory"));}
    }
    Ok(root)
}
fn plain_directory(p:&Path)->io::Result<bool>{
    let m=std::fs::symlink_metadata(p)?;
    Ok(m.is_dir()&&m.file_attributes()&0x400==0)
}
fn cache_version(name:&str)->Option<(u32,u32,u32)>{
    let mut parts=name.split('-');
    let tag=parts.next()?;let pid=parts.next()?;let stamp=parts.next()?;
    if !tag.starts_with('v')||pid.is_empty()||stamp.is_empty()||!pid.bytes().all(|b|b.is_ascii_digit())||!stamp.bytes().all(|b|b.is_ascii_digit())||parts.next().is_some(){return None;}
    pid.parse::<u32>().ok()?;stamp.parse::<u128>().ok()?;
    version(tag)
}
fn recognized_directory(root:&Path,dir:&Path)->bool{
    dir.parent()==Some(root)&&dir.file_name().and_then(|n|n.to_str()).and_then(cache_version).is_some()
        && root.parent().is_some_and(|p|plain_directory(p).unwrap_or(false))
        && plain_directory(root).unwrap_or(false)&&plain_directory(dir).unwrap_or(false)
}
// Return the exact ordinary cache files only if the entire directory is
// recognized. Unknown files, directories and reparse points are untouched.
fn cache_files(root:&Path,dir:&Path)->io::Result<Vec<PathBuf>>{
    if !recognized_directory(root,dir){return Err(io::Error::other("Unrecognized update directory"));}
    let mut files=Vec::new();
    for entry in std::fs::read_dir(dir)?{
        let entry=entry?;
        let name=entry.file_name();
        if name!=INSTALLER&&name!=CHECKSUM{return Err(io::Error::other("Unexpected file in update directory"));}
        let p=entry.path();let m=std::fs::symlink_metadata(&p)?;
        if !m.is_file()||m.file_attributes()&0x400!=0{return Err(io::Error::other("Non-regular update file"));}
        files.push(p);
    }
    // Remove the installer first. A running/locked installer stops cleanup.
    files.sort_by_key(|p|p.file_name().is_some_and(|n|n==CHECKSUM));
    Ok(files)
}
fn remove_cache(root:&Path,dir:&Path)->io::Result<()>{
    let files=cache_files(root,dir)?;
    for file in files{std::fs::remove_file(file)?;}
    std::fs::remove_dir(dir)
}
fn cleanup_at(root:&Path,current:(u32,u32,u32),now:SystemTime){
    if !root.parent().is_some_and(|p|plain_directory(p).unwrap_or(false))||!plain_directory(root).unwrap_or(false){return;}
    let Ok(entries)=std::fs::read_dir(root)else{return;};
    for entry in entries.flatten(){
        let name=entry.file_name();let Some(v)=name.to_str().and_then(cache_version)else{continue;};
        let dir=entry.path();let Ok(files)=cache_files(root,&dir)else{continue;};
        let stale=std::iter::once(&dir).chain(files.iter()).all(|p|{
            std::fs::symlink_metadata(p).and_then(|m|m.modified()).ok().and_then(|t|now.duration_since(t).ok()).is_some_and(|age|age>=STALE_AFTER)
        });
        if v<=current||stale{let _=remove_cache(root,&dir);}
    }
}
fn cleanup_startup(){
    if let (Ok(root),Some(current))=(cache_root(false),version(env!("CARGO_PKG_VERSION"))){cleanup_at(&root,current,SystemTime::now());}
}
pub fn discard(path:&Path){
    if path.file_name().is_some_and(|n|n==INSTALLER){
        if let (Ok(root),Some(dir))=(cache_root(false),path.parent()){let _=remove_cache(&root,dir);}
    }
}
struct CacheGuard{root:PathBuf,dir:PathBuf,keep:bool}
impl Drop for CacheGuard{fn drop(&mut self){if !self.keep{let _=remove_cache(&self.root,&self.dir);}}}
fn worker(f:impl FnOnce()->Option<Event>+Send+'static){
    {let mut s=STATE.lock().unwrap();if s.0||s.1.is_some(){return;}s.0=true;}
    std::thread::spawn(move||{let event=f();let mut s=STATE.lock().unwrap();s.0=false;s.1=event;});
}
pub fn poll()->Option<Event>{STATE.lock().unwrap().1.take()}
pub fn check(manual:bool){worker(move||{if !manual{cleanup_startup();}match query(){
    Ok(Some(r))=>Some(Event::Available(r)),
    Ok(None) if manual=>Some(Event::Current),
    Err(e) if manual=>Some(Event::Failed(format!("Update check failed: {e}"))),
    _=>None
}});}
fn query()->io::Result<Option<Release>>{
    let output=ps()?.args(["-Command",r#"
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$r=Invoke-RestMethod -Uri 'https://api.github.com/repos/zenmeowt/ZenPad/releases/latest' -Headers @{'User-Agent'='ZenPad-Updater';'Accept'='application/vnd.github+json'} -TimeoutSec 20
if($r.draft -or $r.prerelease){throw 'Not a public regular release'}
if(-not ($r.assets.name -contains 'ZenPad-Setup-x64.exe') -or -not ($r.assets.name -contains 'SHA256SUMS.txt')){throw 'Required update assets missing'}
[Console]::WriteLine($r.tag_name)
$n=[string]$r.body
[Console]::Write($n.Substring(0,[Math]::Min($n.Length,1200)))
"#]).output()?;
    if !output.status.success(){return Err(io::Error::other("GitHub release request failed"));}
    let raw=String::from_utf8_lossy(&output.stdout);
    let(tag,notes)=raw.split_once('\n').ok_or_else(||io::Error::other("Invalid release response"))?;
    let tag=tag.trim();let latest=version(tag).filter(|_|tag.starts_with('v')).ok_or_else(||io::Error::other("Invalid release version"))?;
    if latest<=version(env!("CARGO_PKG_VERSION")).unwrap(){return Ok(None);}
    Ok(Some(Release{tag:tag.into(),notes:notes.chars().filter(|c|!c.is_control()||matches!(c,'\n'|'\r'|'\t')).take(650).collect()}))
}
pub fn installed()->bool{std::env::current_exe().ok().and_then(|p|p.parent().map(|d|d.join("unins000.exe").is_file())).unwrap_or(false)}
pub fn open_releases(){if let Ok(mut c)=ps(){let _=c.args(["-Command","Start-Process 'https://github.com/zenmeowt/ZenPad/releases/latest'"]).spawn();}}
pub fn download(r:Release){worker(move||Some(match fetch(&r){Ok(p)=>Event::Ready(p),Err(e)=>Event::Failed(format!("Update download failed: {e}"))}));}
fn fetch(r:&Release)->io::Result<PathBuf>{
    if version(&r.tag).is_none()||!r.tag.starts_with('v'){return Err(io::Error::other("Invalid version"));}
    let dir=cache_root(true)?;
    let unique=dir.join(format!("{}-{}-{}",r.tag,std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
    std::fs::create_dir(&unique)?;
    let mut guard=CacheGuard{root:dir,dir:unique.clone(),keep:false};
    let path=unique.join(INSTALLER);
    let base=format!("{ROOT}/download/{}",r.tag);
    let out=ps()?.env("ZENPAD_UPDATE_BASE",base).env("ZENPAD_UPDATE_DIR",&unique).args(["-Command",r#"
$ErrorActionPreference='Stop'
$base=$env:ZENPAD_UPDATE_BASE
$dir=$env:ZENPAD_UPDATE_DIR
$checksum=Join-Path $dir 'SHA256SUMS.txt'
$installer=Join-Path $dir 'ZenPad-Setup-x64.exe'
Invoke-WebRequest -UseBasicParsing -Uri ($base+'/SHA256SUMS.txt') -OutFile $checksum -TimeoutSec 30
if((Get-Item -LiteralPath $checksum).Length -gt 16384){throw 'Invalid checksum file'}
$lines=@(Get-Content -LiteralPath $checksum | Where-Object {$_ -match '^[0-9a-fA-F]{64}  ZenPad-Setup-x64\.exe$'})
if($lines.Count -ne 1){throw 'Missing installer hash'}
$expected=$lines[0].Substring(0,64)
Invoke-WebRequest -UseBasicParsing -Uri ($base+'/ZenPad-Setup-x64.exe') -OutFile $installer -TimeoutSec 120
if((Get-Item -LiteralPath $installer).Length -gt 67108864){throw 'Installer too large'}
if((Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash -ne $expected){throw 'Hash mismatch'}
"#]).output()?;
    if !out.status.success(){return Err(io::Error::other("Download or checksum verification failed"));}
    guard.keep=true;
    Ok(path)
}
pub fn launch(path:&Path)->io::Result<()>{
    if !installed(){return Err(io::Error::other("Installer-based update requires an installed copy"));}
    let root=cache_root(false)?;
    let cache=path.parent().ok_or_else(||io::Error::other("Update directory unavailable"))?;
    if path.file_name().is_none_or(|n|n!=INSTALLER)||cache_files(&root,cache)?.len()!=2{return Err(io::Error::other("Invalid update cache"));}
    let exe=std::env::current_exe()?;let dir=exe.parent().ok_or_else(||io::Error::other("Install directory unavailable"))?;
    // Wait for this process to release its executable, then run the verified
    // installer in the same directory. Never force-close the editor.
    ps()?.env("ZENPAD_UPDATE_PATH",path).env("ZENPAD_UPDATE_CACHE",&root).env("ZENPAD_UPDATE_EXE",&exe).env("ZENPAD_UPDATE_INSTALL_DIR",dir).env("ZENPAD_UPDATE_PID",std::process::id().to_string()).args(["-Command",r#"
$ErrorActionPreference='Stop'
$success=$false
try {
    $p=Get-Process -Id ([int]$env:ZENPAD_UPDATE_PID) -ErrorAction SilentlyContinue
    if($p -and -not $p.WaitForExit(60000)){throw 'Editor did not exit'}
    $dir=$env:ZENPAD_UPDATE_INSTALL_DIR
    $arg='/SILENT /NORESTART /DIR="'+$dir+'"'
    $r=Start-Process -FilePath $env:ZENPAD_UPDATE_PATH -ArgumentList $arg -Wait -PassThru
    $success=($r.ExitCode -eq 0)
} finally {
    # Only the two updater-owned files; never recurse or follow a link.
    try {
        $cache=Split-Path -LiteralPath $env:ZENPAD_UPDATE_PATH
        $root=$env:ZENPAD_UPDATE_CACHE
        $base=Split-Path -LiteralPath $root
        if((Split-Path -LiteralPath $cache) -eq $root -and
           (Split-Path -Path $cache -Leaf) -match '^v[0-9]+\.[0-9]+\.[0-9]+-[0-9]+-[0-9]+$'){
            $safe=$true
            foreach($d in @($base,$root,$cache)){
                $item=Get-Item -LiteralPath $d -Force
                if(-not $item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){$safe=$false}
            }
            $entries=@(Get-ChildItem -LiteralPath $cache -Force)
            foreach($item in $entries){
                if($item.Name -notin @('ZenPad-Setup-x64.exe','SHA256SUMS.txt') -or $item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)){$safe=$false}
            }
            if($safe){
                foreach($name in @('ZenPad-Setup-x64.exe','SHA256SUMS.txt')){
                    $file=Join-Path $cache $name
                    if(Test-Path -LiteralPath $file -PathType Leaf){[IO.File]::Delete($file)}
                }
                [IO.Directory]::Delete($cache,$false)
            }
        }
    } catch { } # Locked files can be retried on a later launch.
}
if($success){Start-Process -FilePath $env:ZENPAD_UPDATE_EXE}
"#]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;Ok(())
}
#[cfg(test)]mod tests{use super::*;#[test]fn versions(){assert!(version("v0.1.11")>version("v0.1.9"));assert!(version("v0.1.2-preview").is_none());assert!(version("v0.1.2/evil").is_none());}}

#[cfg(test)]
mod cleanup_tests{
    use super::*;
    struct Fixture{base:PathBuf,root:PathBuf}
    impl Fixture{
        fn new()->Self{
            let base=std::env::temp_dir().join(format!("zenpad-cache-test-{}-{}",std::process::id(),SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos()));
            let root=base.join("updates");std::fs::create_dir_all(&root).unwrap();
            std::fs::write(base.join("session.bin"),b"keep notes").unwrap();
            std::fs::write(base.join("theme"),b"keep settings").unwrap();
            Self{base,root}
        }
        fn package(&self,name:&str)->PathBuf{
            let dir=self.root.join(name);std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join(INSTALLER),b"installer").unwrap();
            std::fs::write(dir.join(CHECKSUM),b"checksum").unwrap();dir
        }
    }
    impl Drop for Fixture{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.base);}}
    #[test]fn startup_preserves_active_and_unowned_files(){
        let f=Fixture::new();
        let old=f.package("v0.1.12-123-456");let current=f.package("v0.1.14-123-457");
        let future=f.package("v0.1.15-123-458");
        let unknown=f.package("my-files");
        let mixed=f.package("v0.1.10-123-459");std::fs::write(mixed.join("notes.txt"),b"keep").unwrap();
        cleanup_at(&f.root,(0,1,14),SystemTime::now());
        assert!(!old.exists()&&!current.exists());assert!(future.join(INSTALLER).exists());
        assert!(unknown.join(INSTALLER).exists()&&mixed.join(INSTALLER).exists()&&mixed.join("notes.txt").exists());
        assert_eq!(std::fs::read(f.base.join("session.bin")).unwrap(),b"keep notes");
        assert_eq!(std::fs::read(f.base.join("theme")).unwrap(),b"keep settings");
        cleanup_at(&f.root,(0,1,14),SystemTime::now()+STALE_AFTER+Duration::from_secs(60));
        assert!(!future.exists());assert!(unknown.exists()&&mixed.exists());
    }
    #[test]fn failed_download_guard_removes_only_owned_files(){
        let f=Fixture::new();let dir=f.package("v0.1.15-123-999");
        {let _guard=CacheGuard{root:f.root.clone(),dir:dir.clone(),keep:false};}
        assert!(!dir.exists());assert!(f.base.join("session.bin").exists());
    }
    #[test]fn reject_unrecognized_paths(){
        assert!(cache_version("v0.1.14-123-456").is_some());
        for name in ["v0.1.14","v0.1.14-123-456-more","v0.1.14-preview-123-456","v0.1.14-foo-1","v0.1.14-1-"]{assert!(cache_version(name).is_none());}
        let f=Fixture::new();assert!(remove_cache(&f.root,&f.base).is_err());assert!(f.base.exists());
    }
}
