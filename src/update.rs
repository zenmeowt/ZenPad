//! Explicitly authorized updates from the public ZenPad repository.
//! No document data is passed to the network or helper processes.
use std::{io,path::{Path,PathBuf},process::{Command,Stdio},os::windows::process::CommandExt,sync::Mutex};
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
fn worker(f:impl FnOnce()->Option<Event>+Send+'static){
    {let mut s=STATE.lock().unwrap();if s.0||s.1.is_some(){return;}s.0=true;}
    std::thread::spawn(move||{let event=f();let mut s=STATE.lock().unwrap();s.0=false;s.1=event;});
}
pub fn poll()->Option<Event>{STATE.lock().unwrap().1.take()}
pub fn check(manual:bool){worker(move||match query(){
    Ok(Some(r))=>Some(Event::Available(r)),
    Ok(None) if manual=>Some(Event::Current),
    Err(e) if manual=>Some(Event::Failed(format!("Update check failed: {e}"))),
    _=>None
});}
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
    let dir=std::env::var_os("LOCALAPPDATA").map(PathBuf::from).ok_or_else(||io::Error::other("LocalAppData unavailable"))?.join("ZenPad").join("updates");
    std::fs::create_dir_all(&dir)?;
    let unique=dir.join(format!("{}-{}-{}",r.tag,std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
    std::fs::create_dir(&unique)?;
    let path=unique.join("ZenPad-Setup-x64.exe");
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
    if !out.status.success(){let _=std::fs::remove_dir_all(unique);return Err(io::Error::other("Download or checksum verification failed"));}
    Ok(path)
}
pub fn launch(path:&Path)->io::Result<()>{
    if !installed(){return Err(io::Error::other("Installer-based update requires an installed copy"));}
    let exe=std::env::current_exe()?;let dir=exe.parent().ok_or_else(||io::Error::other("Install directory unavailable"))?;
    // Wait for this process to release its executable, then run the verified
    // installer in the same directory. Never force-close the editor.
    ps()?.env("ZENPAD_UPDATE_PATH",path).env("ZENPAD_UPDATE_EXE",&exe).env("ZENPAD_UPDATE_INSTALL_DIR",dir).env("ZENPAD_UPDATE_PID",std::process::id().to_string()).args(["-Command",r#"
$ErrorActionPreference='Stop'
$p=Get-Process -Id ([int]$env:ZENPAD_UPDATE_PID) -ErrorAction SilentlyContinue
if($p -and -not $p.WaitForExit(60000)){exit 1}
$dir=$env:ZENPAD_UPDATE_INSTALL_DIR
$arg='/SILENT /NORESTART /DIR="'+$dir+'"'
$r=Start-Process -FilePath $env:ZENPAD_UPDATE_PATH -ArgumentList $arg -Wait -PassThru
if($r.ExitCode -eq 0){Start-Process -FilePath $env:ZENPAD_UPDATE_EXE}
"#]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;Ok(())
}
#[cfg(test)]mod tests{use super::*;#[test]fn versions(){assert!(version("v0.1.11")>version("v0.1.9"));assert!(version("v0.1.2-preview").is_none());assert!(version("v0.1.2/evil").is_none());}}
