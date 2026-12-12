//! Native Win32 interface. No webview, external runtime, network, or telemetry.
#![allow(non_snake_case, clippy::too_many_arguments)]
use std::{ffi::c_void, os::windows::ffi::{OsStrExt, OsStringExt}, path::{Path,PathBuf}, ptr, mem::size_of, cell::{Cell,RefCell}};
use zenpad::{self as core, Document, Encoding, Ending, Session, MAX_FILE, MAX_SESSION, MAX_TABS};
use crate::scroll::{ScrollModel,WheelAccumulator,TabViewport,tab_destination};
use crate::{notepad,search,update,spelling,writing,text_offsets,recent,markdown,recovery};
type H = *mut c_void;
type W = usize;
type L = isize;
const NULL:H=ptr::null_mut();
const WM_ERASEBKGND:u32=0x14;const WM_CREATE:u32=1;const WM_DESTROY:u32=2;const WM_SIZE:u32=5;const WM_CLOSE:u32=0x10;const WM_COMMAND:u32=0x111;const WM_TIMER:u32=0x113;const WM_DRAWITEM:u32=0x2b;const WM_CTLCOLOREDIT:u32=0x133;const WM_CTLCOLORSTATIC:u32=0x138;const WM_DROPFILES:u32=0x233;const WM_SETFONT:u32=0x30;const WM_SETREDRAW:u32=0xb;const WM_KEYDOWN:u32=0x100;const WM_GETFONT:u32=0x31;
const WM_COPYDATA:u32=0x4a; const WM_RUN_COMMAND:u32=0x8001; const WM_SMOKE_STEP:u32=0x8002; const WM_ROUTE_WHEEL:u32=0x8003; const WM_RELAYOUT:u32=0x8004; const WM_REPAINT_CONTROL:u32=0x8005;const WM_EDITOR_CONTEXT:u32=0x8006;const WM_TAB_REORDER:u32=0x8007; const TAB_PREV:u16=194; const TAB_NEXT:u16=195; const WM_NCCALCSIZE:u32=0x83; const WM_NCHITTEST:u32=0x84; const WM_GETMINMAXINFO:u32=0x24;
const MINIMIZE:u16=178; const MAXIMIZE:u16=179; const WINDOW_CLOSE:u16=180;
const OPEN_PATH_TAG:usize=0x5a500201;
const ID_STATUS:u16=910; const ID_SCROLL:u16=914; const ID_HSCROLL:u16=915; const ID_TAB_STRIP:u16=916; const GLASS:u16=181;
const IMPORT:u16=182; const AUTO_IMPORT:u16=193; const NEW_MD:u16=183; const SAVE_ALL:u16=184; const SETTINGS_BACK:u16=185; const SETTINGS_UP:u16=186; const SETTINGS_DOWN:u16=187; const THEME_SYSTEM:u16=188; const THEME_LIGHT:u16=189; const THEME_DARK:u16=190; const FONT_STYLE:u16=191; const FORMAT_DEFAULT:u16=192; const ID_TAB_CLOSE:u16=2200; const ID_SETTING:u16=3000;
const WM_PAINT:u32=0x000f; const WM_MOUSEMOVE:u32=0x0200; const WM_LBUTTONDOWN:u32=0x0201; const WM_LBUTTONUP:u32=0x0202; const WM_MOUSEWHEEL:u32=0x020a; const WM_CAPTURECHANGED:u32=0x0215; const WM_MOUSELEAVE:u32=0x02a3; const EM_GETRECT:u32=0x00b2; const EM_GETLINECOUNT:u32=0x00ba; const EM_GETFIRSTVISIBLELINE:u32=0x00ce;
const WS_CLIPSIBLINGS:u32=0x04000000; const WS_CLIPCHILDREN:u32=0x02000000;
const EM_GETSEL:u32=0xb0;const EM_SETSEL:u32=0xb1;const EM_LINESCROLL:u32=0xb6;const EM_LINEINDEX:u32=0xbb;const EM_REPLACESEL:u32=0xc2;const EM_SETLIMITTEXT:u32=0xc5;const EM_LINEFROMCHAR:u32=0xc9;const EM_SCROLLCARET:u32=0xb7;const EM_UNDO:u32=0xc7;const EM_CANUNDO:u32=0xc6;
const WS_CHILD:u32=0x40000000;const WS_VISIBLE:u32=0x10000000;const WS_TABSTOP:u32=0x10000;const WS_VSCROLL:u32=0x200000;const WS_HSCROLL:u32=0x100000;const ZENPAD_WINDOW_STYLE:u32=0x80040000|0x00020000|0x00010000|WS_CLIPCHILDREN;const ES_MULTILINE:u32=4;const ES_AUTOVSCROLL:u32=0x40;const ES_AUTOHSCROLL:u32=0x80;const ES_WANTRETURN:u32=0x1000;const BS_OWNERDRAW:u32=0xb;
const ID_TAB:u16=2000;const ID_EDITOR:u16=900;const ID_FIND:u16=901;const ID_REPLACE:u16=902;const ID_GOTO:u16=903;const FINDPREV:u16=154;const GOTO_ACTION:u16=155;const CHECK_UPDATE:u16=196;const WRITING_MENU:u16=197;const SPELL:u16=198;const AUTO_TOGGLE:u16=199;const WRITE_UPPER:u16=500;const WRITE_LOWER:u16=501;const WRITE_TRIM:u16=502;const WRITE_SENTENCE:u16=503;const WRITE_STATS:u16=504;const REDO:u16=505;const MATCH_CASE:u16=506;const WHOLE_WORD:u16=507;const RECENT_MENU:u16=508;const PRINT:u16=509;const CHOOSE_FONT:u16=510;const DELETE_SELECTION:u16=511;const NEW_WINDOW:u16=512;const MOVE_WINDOW:u16=513;const OPEN_WORKSPACE:u16=514;const PAGE_SETUP:u16=515;const PRINT_PREVIEW:u16=516;const MARKDOWN_PREVIEW:u16=517;const EN_CHANGE:u16=0x300;
const NEW:u16=100;const OPEN:u16=101;const SAVE:u16=102;const SAVEAS:u16=103;const CLOSE:u16=104;const EXIT:u16=105;const UNDO:u16=110;const CUT:u16=111;const COPY:u16=112;const PASTE:u16=113;const SELECTALL:u16=114;const FIND:u16=115;const REPLACE:u16=116;const GOTO:u16=117;const WRAP:u16=120;const DARK:u16=121;const FONTPLUS:u16=122;const FONTMINUS:u16=123;const MONO:u16=124;const RESTORE:u16=125;const FORMAT:u16=126;const PREV:u16=130;const NEXT:u16=131;const LEFT:u16=132;const RIGHT:u16=133;const H1:u16=140;const LIST:u16=141;const BOLD:u16=142;const ITALIC:u16=143;const STRIKE:u16=144;const LINK:u16=145;const TABLE:u16=146;const FINDNEXT:u16=150;const REPLACEONE:u16=151;const REPLACEALL:u16=152;const HIDEFIND:u16=153;const FILEMENU:u16=160;const EDITMENU:u16=161;const VIEWMENU:u16=162;const SETMENU:u16=163;const ENC:u16=164;const EOL:u16=165;const E_UTF8:u16=170;const E_BOM:u16=171;const E_LE:u16=172;const E_BE:u16=173;const E_ANSI:u16=174;const L_CRLF:u16=175;const L_LF:u16=176;const L_CR:u16=177;
#[repr(C)]#[derive(Default,Clone,Copy)]struct Point{x:i32,y:i32}
#[repr(C)]#[derive(Default,Clone,Copy)]struct Rect{left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)]struct Msg{hwnd:H,message:u32,wParam:W,lParam:L,time:u32,pt:Point,lPrivate:u32}
#[repr(C)]struct PaintStruct{dc:H,erase:i32,rect:Rect,restore:i32,inc_update:i32,reserved:[u8;32]}
#[repr(C)]struct TextMetric{height:i32,ascent:i32,descent:i32,internal_leading:i32,external_leading:i32,average_width:i32,max_width:i32,weight:i32,overhang:i32,aspect_x:i32,aspect_y:i32,first:u16,last:u16,default_char:u16,break_char:u16,italic:u8,underlined:u8,struck_out:u8,pitch_family:u8,char_set:u8}
#[repr(C)]struct TrackMouse{size:u32,flags:u32,hwnd:H,hover_time:u32}
#[repr(C)]struct Margins{left:i32,right:i32,top:i32,bottom:i32}
#[repr(C)]struct CopyData{tag:usize,bytes:u32,data:*const c_void}
#[repr(C)]struct MonitorInfo{size:u32,monitor:Rect,work:Rect,flags:u32}
#[repr(C)]struct MinMaxInfo{reserved:Point,max_size:Point,max_position:Point,min_track:Point,max_track:Point}
#[repr(C)]struct WndClass{style:u32,proc:Option<unsafe extern "system" fn(H,u32,W,L)->L>,cbClsExtra:i32,cbWndExtra:i32,instance:H,icon:H,cursor:H,background:H,menu:*const u16,class:*const u16}
#[repr(C)]struct DrawItem{ctl_type:u32,ctl_id:u32,item_id:u32,item_action:u32,item_state:u32,hwnd:H,dc:H,rect:Rect,item_data:usize}
#[repr(C)]struct LogFont{height:i32,width:i32,escapement:i32,orientation:i32,weight:i32,italic:u8,underline:u8,strike:u8,charset:u8,out_precision:u8,clip_precision:u8,quality:u8,pitch:u8,face:[u16;32]}
#[repr(C)]struct ChooseFont{size:u32,owner:H,dc:H,log_font:*mut LogFont,point_size:i32,flags:u32,color:u32,data:L,hook:usize,template:*const u16,instance:H,style:*mut u16,font_type:u16,alignment:u16,min:i32,max:i32}
#[repr(C)]struct PrintDialog{size:u32,owner:H,dev_mode:H,dev_names:H,dc:H,flags:u32,from:u16,to:u16,min:u16,max:u16,copies:u16,instance:H,data:L,print_hook:usize,setup_hook:usize,print_template:*const u16,setup_template:*const u16,print_handle:H,setup_handle:H}
#[repr(C)]struct PageSetup{size:u32,owner:H,dev_mode:H,dev_names:H,flags:u32,paper:Point,min_margin:Rect,margin:Rect,instance:H,data:L,setup_hook:usize,paint_hook:usize,template:*const u16,template_handle:H}
#[repr(C)]struct DocInfo{size:i32,name:*const u16,output:*const u16,data_type:*const u16,kind:u32}
#[repr(C,packed(4))]struct FormatRange{dc:H,target:H,area:Rect,page:Rect,start:i32,end:i32}
#[link(name="comdlg32")]extern "system"{fn ChooseFontW(p:*mut ChooseFont)->i32;fn PrintDlgW(p:*mut PrintDialog)->i32;fn PageSetupDlgW(p:*mut PageSetup)->i32;}
#[link(name="kernel32")]extern "system"{fn GlobalFree(h:H)->H;fn GlobalLock(h:H)->H;fn GlobalUnlock(h:H)->i32;fn GlobalSize(h:H)->usize;fn GetCurrentProcess()->H;}
#[link(name="gdi32")]extern "system"{fn GetDeviceCaps(dc:H,index:i32)->i32;fn StartDocW(dc:H,info:*const DocInfo)->i32;fn StartPage(dc:H)->i32;fn EndPage(dc:H)->i32;fn EndDoc(dc:H)->i32;fn AbortDoc(dc:H)->i32;fn CreateDCW(driver:*const u16,device:*const u16,output:*const u16,mode:H)->H;fn CreateEnhMetaFileW(dc:H,file:*const u16,frame:*const Rect,description:*const u16)->H;fn CloseEnhMetaFile(dc:H)->H;fn PlayEnhMetaFile(dc:H,meta:H,r:*const Rect)->i32;fn DeleteEnhMetaFile(meta:H)->i32;}
struct PrintResources{dc:H,mode:H,names:H}
impl Drop for PrintResources{fn drop(&mut self){unsafe{if !self.dc.is_null(){DeleteDC(self.dc);}for p in [self.mode,self.names]{if !p.is_null(){GlobalFree(p);}}}}}
struct PrinterSettings{mode:H,names:H}
impl Drop for PrinterSettings{fn drop(&mut self){unsafe{for h in [self.mode,self.names]{if !h.is_null(){GlobalFree(h);}}}}}
thread_local!{static PRINTER_SETTINGS:RefCell<PrinterSettings>=const{RefCell::new(PrinterSettings{mode:NULL,names:NULL})};}
fn take_printer()->PrinterSettings{PRINTER_SETTINGS.with(|v|std::mem::replace(&mut *v.borrow_mut(),PrinterSettings{mode:NULL,names:NULL}))}
fn store_printer(mode:H,names:H){PRINTER_SETTINGS.with(|v|*v.borrow_mut()=PrinterSettings{mode,names});}
fn take_printer_handles()->(H,H){let mut p=take_printer();let result=(p.mode,p.names);p.mode=NULL;p.names=NULL;result}
fn page_margins()->Rect{
    let fallback=Rect{left:500,top:500,right:500,bottom:500};
    let Some(b)=pref_path("print-margins").and_then(|p|core::read_limited(&p,16).ok()).filter(|b|b.len()==16)else{return fallback;};
    let v:Vec<i32>=b.chunks_exact(4).map(|c|i32::from_le_bytes(c.try_into().unwrap())).collect();
    if v.iter().any(|&n|!(0..=10000).contains(&n)){fallback}else{Rect{left:v[0],top:v[1],right:v[2],bottom:v[3]}}
}
fn save_margins(r:Rect)->std::io::Result<()>{
    let mut b=Vec::new();for n in [r.left,r.top,r.right,r.bottom]{if !(0..=10000).contains(&n){return Err(std::io::Error::other("Invalid margin"));}b.extend(n.to_le_bytes());}
    write_blob_pref("print-margins",&b)
}
fn preview_printer()->Option<PrintResources>{
    let handles=PRINTER_SETTINGS.with(|v|{let p=v.borrow();(p.mode,p.names)});
    unsafe{
        if !handles.0.is_null()&&!handles.1.is_null(){
            let mode=GlobalLock(handles.0);let names=GlobalLock(handles.1);
            let mut dc=NULL;
            if !mode.is_null()&&!names.is_null()&&GlobalSize(handles.1)>=8{
                let data=std::slice::from_raw_parts(names.cast::<u16>(),GlobalSize(handles.1)/2);
                let offset=|i:usize|{let n=data[i]as usize;if n>=4&&n<data.len()&&data[n..].contains(&0){Some(data.as_ptr().add(n))}else{None}};
                if let(Some(driver),Some(device),Some(output))=(offset(0),offset(1),offset(2)){dc=CreateDCW(driver,device,output,mode);}
            }
            if !mode.is_null(){GlobalUnlock(handles.0);}if !names.is_null(){GlobalUnlock(handles.1);}
            if !dc.is_null(){return Some(PrintResources{dc,mode:NULL,names:NULL});}
        }
        let mut pd:PrintDialog=std::mem::zeroed();pd.size=size_of::<PrintDialog>()as u32;pd.flags=0x400|0x100;
        let ok=PrintDlgW(&mut pd);let r=PrintResources{dc:pd.dc,mode:pd.dev_mode,names:pd.dev_names};
        if ok!=0&&!r.dc.is_null(){Some(r)}else{None}
    }
}
fn print_rectangles(dc:H)->Option<(Rect,Rect)>{
    let cap=|i|unsafe{GetDeviceCaps(dc,i)};
    let (dx,dy)=(cap(88),cap(90));if dx<=0||dy<=0{return None;}
    let tx=|n:i32|(i64::from(n)*1440/i64::from(dx)).clamp(0,i64::from(i32::MAX))as i32;
    let ty=|n:i32|(i64::from(n)*1440/i64::from(dy)).clamp(0,i64::from(i32::MAX))as i32;
    let (width,height)=(tx(cap(8)),ty(cap(10)));if width<=0||height<=0{return None;}
    let margin=page_margins();
    let twips=|n:i32|n.saturating_mul(1440)/1000;
    let page_w=tx(cap(110)).max(width);let page_h=ty(cap(111)).max(height);
    let off_x=tx(cap(112));let off_y=ty(cap(113));
    let area=Rect{left:(twips(margin.left)-off_x).max(0),top:(twips(margin.top)-off_y).max(0),
        right:(page_w-twips(margin.right)-off_x).min(width),bottom:(page_h-twips(margin.bottom)-off_y).min(height)};
    if area.right<=area.left||area.bottom<=area.top{return None;}
    Some((area,Rect{left:0,top:0,right:page_w,bottom:page_h}))
}
fn render_print_pages(h:H,dc:H,area:Rect,page:Rect,name:&str)->Result<(),String>{
    let end=rich_units(h).len()as i32;
    if end==0{return Err("There is no text to print.".into());}
    let title=w(name);let info=DocInfo{size:size_of::<DocInfo>()as i32,name:title.as_ptr(),output:ptr::null(),data_type:ptr::null(),kind:0};
    if unsafe{StartDocW(dc,&info)}<=0{return Err("Windows could not start the print job.".into());}
    let mut pos=0;let mut pages=0;let mut success=true;
    while pos<end{
        if pages>=5000||unsafe{StartPage(dc)}<=0{success=false;break;}
        let range=FormatRange{dc,target:dc,area,page,start:pos,end};
        let next=send(h,0x0439,1,&range as *const _ as L);
        if next<=pos as L||unsafe{EndPage(dc)}<=0{success=false;break;}
        pos=next.min(end as L)as i32;pages+=1;
    }
    send(h,0x0439,0,0);
    if success&&unsafe{EndDoc(dc)}>0{Ok(())}else{unsafe{AbortDoc(dc);}Err("Printing failed or exceeded the page limit.".into())}
}
#[repr(C)]struct OpenFileName{size:u32,owner:H,instance:H,filter:*const u16,custom:*mut u16,max_custom:u32,filter_index:u32,file:*mut u16,max_file:u32,file_title:*mut u16,max_file_title:u32,initial_dir:*const u16,title:*const u16,flags:u32,file_offset:u16,file_ext:u16,def_ext:*const u16,custom_data:L,hook:usize,template:*const u16,reserved:H,reserved2:u32,flags_ex:u32}
#[link(name="user32")]extern "system"{fn RegisterClassW(c:*const WndClass)->u16;fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,inst:H,param:H)->H;fn DefWindowProcW(h:H,m:u32,w:W,l:L)->L;fn ShowWindow(h:H,show:i32)->i32;fn UpdateWindow(h:H)->i32;fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32;fn TranslateMessage(m:*const Msg)->i32;fn DispatchMessageW(m:*const Msg)->L;fn PostQuitMessage(code:i32);fn SendMessageW(h:H,m:u32,w:W,l:L)->L;fn GetWindowTextLengthW(h:H)->i32;fn GetWindowTextW(h:H,s:*mut u16,max:i32)->i32;fn SetWindowTextW(h:H,s:*const u16)->i32;fn DestroyWindow(h:H)->i32;fn MoveWindow(h:H,x:i32,y:i32,w:i32,hg:i32,repaint:i32)->i32;fn GetClientRect(h:H,r:*mut Rect)->i32;fn GetWindowRect(h:H,r:*mut Rect)->i32;fn GetDlgCtrlID(h:H)->i32;fn SetFocus(h:H)->H;fn GetFocus()->H;fn GetKeyState(k:i32)->i16;fn SetTimer(h:H,id:usize,ms:u32,cb:usize)->usize;fn KillTimer(h:H,id:usize)->i32;fn MessageBoxW(h:H,s:*const u16,t:*const u16,flags:u32)->i32;fn LoadCursorW(h:H,id:*const u16)->H;fn LoadIconW(h:H,id:*const u16)->H;fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32;fn FillRect(dc:H,r:*const Rect,brush:H)->i32;fn DrawTextW(dc:H,s:*const u16,n:i32,r:*mut Rect,format:u32)->i32;fn CreatePopupMenu()->H;fn AppendMenuW(h:H,flags:u32,id:usize,s:*const u16)->i32;fn TrackPopupMenu(h:H,flags:u32,x:i32,y:i32,res:i32,owner:H,r:*const Rect)->u32;fn DestroyMenu(h:H)->i32;fn SetProcessDPIAware()->i32;fn GetDpiForWindow(h:H)->u32;}
#[link(name="user32")]extern "system" {
    fn FindWindowW(class:*const u16,title:*const u16)->H;
    fn SendMessageTimeoutW(h:H,m:u32,w:W,l:L,flags:u32,timeout:u32,result:*mut usize)->L;
    fn PostMessageW(h:H,m:u32,w:W,l:L)->i32;
    fn SetForegroundWindow(h:H)->i32;
    fn IsIconic(h:H)->i32; fn IsZoomed(h:H)->i32;
    fn ScreenToClient(h:H,p:*mut Point)->i32;
    fn ChildWindowFromPointEx(h:H,p:Point,flags:u32)->H;
    fn GetSystemMetricsForDpi(index:i32,dpi:u32)->i32;
    fn SetProcessDpiAwarenessContext(context:H)->i32;
    fn GetNextDlgTabItem(dialog:H,control:H,previous:i32)->H;
    fn MonitorFromWindow(h:H,flags:u32)->H;
    fn GetMonitorInfoW(h:H,info:*mut MonitorInfo)->i32;
    fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,ht:i32,flags:u32)->i32;
    fn DrawIconEx(dc:H,x:i32,y:i32,icon:H,w:i32,h:i32,step:u32,brush:H,flags:u32)->i32;
    fn BeginPaint(h:H,p:*mut PaintStruct)->H;
    fn EndPaint(h:H,p:*const PaintStruct)->i32;
    fn GetDC(h:H)->H;
    fn ReleaseDC(h:H,dc:H)->i32;
    fn SetCapture(h:H)->H;
    fn GetCapture()->H;
    fn ReleaseCapture()->i32;
    fn TrackMouseEvent(t:*mut TrackMouse)->i32;
    fn EnableWindow(h:H,on:i32)->i32;
    fn GetActiveWindow()->H;
    fn SetActiveWindow(h:H)->H;
    fn IsWindow(h:H)->i32;
    fn IsChild(parent:H,child:H)->i32;
    fn RedrawWindow(h:H,rect:*const Rect,region:H,flags:u32)->i32;
    fn GetWindowLongW(h:H,index:i32)->i32;
    fn ClientToScreen(h:H,p:*mut Point)->i32;
    fn MapWindowPoints(from:H,to:H,points:*mut Point,count:u32)->i32;
    fn GetParent(h:H)->H;
    fn SystemParametersInfoW(action:u32,param:u32,data:*mut c_void,flags:u32)->i32;
    fn GetCursorPos(p:*mut Point)->i32;
}
#[link(name="gdi32")]extern "system" {
    fn GetStockObject(id:i32)->H;
    fn CreateCompatibleDC(dc:H)->H;
    fn CreateCompatibleBitmap(dc:H,width:i32,height:i32)->H;
    fn DeleteDC(dc:H)->i32;
    fn SetViewportOrgEx(dc:H,x:i32,y:i32,old:*mut Point)->i32;
    fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:u32)->i32;
    fn GetTextMetricsW(dc:H,metrics:*mut TextMetric)->i32;
    fn GetTextExtentPoint32W(dc:H,text:*const u16,count:i32,size:*mut Point)->i32;
    fn RoundRect(dc:H,l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->i32;
    fn Ellipse(dc:H,l:i32,t:i32,r:i32,b:i32)->i32;
    fn CreatePen(style:i32,width:i32,color:u32)->H;
    fn MoveToEx(dc:H,x:i32,y:i32,old:*mut Point)->i32;
    fn LineTo(dc:H,x:i32,y:i32)->i32;
}
#[link(name="gdi32")]extern "system"{fn CreateSolidBrush(color:u32)->H;fn DeleteObject(h:H)->i32;fn SetTextColor(dc:H,c:u32)->u32;fn SetBkColor(dc:H,c:u32)->u32;fn SetBkMode(dc:H,mode:i32)->i32;fn SelectObject(dc:H,obj:H)->H;fn CreateFontW(h:i32,w:i32,esc:i32,orient:i32,weight:i32,italic:u32,under:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->H;}
#[link(name="kernel32")]extern "system"{fn GetModuleHandleW(name:*const u16)->H;fn LoadLibraryExW(name:*const u16,file:H,flags:u32)->H;fn CreateMutexW(attr:H,initial:i32,name:*const u16)->H;fn GetLastError()->u32;fn CloseHandle(h:H)->i32;}
#[link(name="comdlg32")]extern "system"{fn GetOpenFileNameW(o:*mut OpenFileName)->i32;fn GetSaveFileNameW(o:*mut OpenFileName)->i32;fn CommDlgExtendedError()->u32;}
#[link(name="shell32")]extern "system"{fn DragAcceptFiles(h:H,on:i32);fn DragQueryFileW(drop:H,i:u32,s:*mut u16,n:u32)->u32;fn DragFinish(drop:H);}
#[link(name="dwmapi")]extern "system"{fn DwmSetWindowAttribute(h:H,attr:u32,v:*const c_void,n:u32)->i32;fn DwmExtendFrameIntoClientArea(h:H,margins:*const Margins)->i32;}
fn w(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
#[repr(C)]struct GetTextLengthEx{flags:u32,codepage:u32}
#[repr(C,packed(4))]struct GetTextEx{bytes:u32,flags:u32,codepage:u32,default_char:*const u8,used_default:*mut i32}
fn rich(h:H)->bool{!h.is_null()&&unsafe{GetDlgCtrlID(h)}==ID_EDITOR as i32}
fn rich_units(h:H)->Vec<u16>{
    TEXT_READS.with(|v|v.set(v.get().saturating_add(1)));
    let length=GetTextLengthEx{flags:0x0a,codepage:1200};
    let n=send(h,0x045f,&length as *const _ as W,0).max(0)as usize;
    let mut b=vec![0u16;n.saturating_add(1)];
    let get=GetTextEx{bytes:(b.len()*2)as u32,flags:0,codepage:1200,default_char:ptr::null(),used_default:ptr::null_mut()};
    let copied=send(h,0x045e,&get as *const _ as W,b.as_mut_ptr()as L).max(0)as usize;
    b.truncate(copied.min(n));b
}
fn text(h:H)->String{
    if rich(h){return core::normalize(&String::from_utf16_lossy(&rich_units(h)),Ending::CrLf);}
    unsafe{let n=GetWindowTextLengthW(h).max(0)as usize;let mut b=vec![0;n+1];let n=GetWindowTextW(h,b.as_mut_ptr(),b.len()as i32).max(0)as usize;String::from_utf16_lossy(&b[..n])}
}
#[repr(C)]struct CharFormatW{size:u32,mask:u32,effects:u32,height:i32,offset:i32,color:u32,charset:u8,pitch:u8,face:[u16;32]}
fn rich_colors(h:H){
    let p=palette();
    send(h,0x0443,0,p.bg()as L); // EM_SETBKGNDCOLOR
    let cf=CharFormatW{size:size_of::<CharFormatW>()as u32,mask:0x40000000,effects:0,height:0,offset:0,color:p.fg(),charset:1,pitch:0,face:[0;32]};
    // Plain-text mode uses a single uniform character format.
    send(h,0x0444,0,&cf as *const _ as L);
}
fn rich_wrap(h:H,wrap:bool){
    // EM_SETOPTIONS: clear/set ECO_AUTOHSCROLL, then set target width.
    send(h,0x044d,if wrap{3}else{2},if wrap{!0x80isize}else{0x80});
    send(h,0x0448,0,if wrap{0}else{1});
}
unsafe extern "system" fn no_native_autocorrect(_language:u16,_before:*const u16,_after:*mut u16,_capacity:i32,replaced:*mut i32)->i32{
    if !replaced.is_null(){*replaced=0;}0
}
fn rich_proofing(h:H,enabled:bool){
    const CTF:L=0x00810000; // SES_USECTF | SES_CTFALLOWPROOFING; no embedding.
    send(h,0x04cc,if enabled{CTF as W}else{0},CTF);
    let lang=send(h,0x0479,0,0);
    // Native underlines via IMF_SPELLCHECKING. Keep touch autocorrect disabled;
    // the existing conservative opt-in space handler owns app autocorrection.
    send(h,0x04ea,no_native_autocorrect as *const () as W,0);
    send(h,0x0478,0,(lang&!(0x0800|0x4000))|if enabled{0x0800}else{0});
}
fn rich_position(h:H)->Point{let mut p=Point::default();send(h,0x04dd,0,&mut p as *mut _ as L);p}
fn rich_scroll(h:H,p:Point){send(h,0x04de,0,&p as *const _ as L);}

// Record changes before the parent can reenter an already borrowed App.
// Programmatic changes also mark the editor because RichEdit does not emit
// EN_CHANGE for every form of WM_SETTEXT.
thread_local!{
    static EDIT_PENDING:RefCell<Vec<H>>=const{RefCell::new(Vec::new())};
    static TEXT_READS:Cell<u64>=const{Cell::new(0)};
}
fn mark_edit(h:H){EDIT_PENDING.with(|p|{let mut p=p.borrow_mut();if !p.contains(&h){p.push(h);}});}
fn forget_edit(h:H){EDIT_PENDING.with(|p|p.borrow_mut().retain(|&v|v!=h));}
fn pending_edit(h:H)->bool{EDIT_PENDING.with(|p|p.borrow().contains(&h))}
fn set(h:H,s:&str){unsafe{if SetWindowTextW(h,w(s).as_ptr())!=0&&rich(h){mark_edit(h);}}}
fn set_if_changed(h:H,s:&str){if text(h)!=s{set(h,s);}}
fn send(h:H,m:u32,w:W,l:L)->L{unsafe{SendMessageW(h,m,w,l)}}
fn ask(h:H,s:&str,flags:u32)->i32{if TEST_ROOT.with(|r|r.borrow().is_some()){return if flags==0x33{7}else if flags==0x34{6}else{1};}if !h.is_null(){if let Some(result)=themed_dialog(h,s,flags){return result;}}unsafe{MessageBoxW(h,w(s).as_ptr(),w("ZenPad").as_ptr(),flags)}}
fn error(h:H,e:impl std::fmt::Display){ask(h,&e.to_string(),0x10);}
fn color(r:u8,g:u8,b:u8)->u32{r as u32|((g as u32)<<8)|((b as u32)<<16)}
#[link(name="comctl32")]extern "system"{
    fn SetWindowSubclass(h:H,proc:Option<unsafe extern "system" fn(H,u32,W,L,usize,usize)->L>,id:usize,data:usize)->i32;
    fn RemoveWindowSubclass(h:H,proc:Option<unsafe extern "system" fn(H,u32,W,L,usize,usize)->L>,id:usize)->i32;
    fn DefSubclassProc(h:H,m:u32,w:W,l:L)->L;
}
#[link(name="uxtheme")]extern "system"{fn SetWindowTheme(h:H,app:*const u16,sub:*const u16)->i32;}
unsafe extern "system" fn button_paint_subclass(h:H,m:u32,wv:W,lv:L,id:usize,_data:usize)->L{
    if m==WM_ERASEBKGND{return 1;}
    if m==WM_NCHITTEST&&!native_frame(){
        let parent=GetParent(h);
        if !parent.is_null()&&IsZoomed(parent)==0{
            let mut p=Point{x:(lv as u16 as i16)as i32,y:((lv>>16)as u16 as i16)as i32};
            ScreenToClient(parent,&mut p);let mut r=Rect::default();GetClientRect(parent,&mut r);
            let edge=(6*GetDpiForWindow(parent).max(96)as i32/96).max(4);
            if p.x<edge||p.x>=r.right-edge||p.y<edge||p.y>=r.bottom-edge{return -1;}
        }
    }
    if m==0x82{RemoveWindowSubclass(h,Some(button_paint_subclass),id);}
    DefSubclassProc(h,m,wv,lv)
}
// Route both mouse and keyboard context requests to the owning application.
// Posting avoids borrowing APP inside a synchronous RichEdit notification.
unsafe extern "system" fn editor_context_subclass(h:H,m:u32,wv:W,lv:L,id:usize,_data:usize)->L{
    let context=match m{
        0x0205=>{ // WM_RBUTTONUP: RichEdit may not generate WM_CONTEXTMENU itself.
            let mut p=Point{x:(lv as u16 as i16)as i32,y:((lv>>16)as u16 as i16)as i32};
            ClientToScreen(h,&mut p);Some(((p.y as u16 as usize)<<16|p.x as u16 as usize)as L)
        },
        0x007b=>Some(lv), // WM_CONTEXTMENU, including keyboard/assistive technology.
        WM_KEYDOWN if wv==0x5d||(wv==0x79&&GetKeyState(0x10)<0)=>Some(-1),
        _=>None
    };
    if let Some(point)=context{PostMessageW(GetParent(h),WM_EDITOR_CONTEXT,h as W,point);return 0;}
    if m==0x82{forget_edit(h);RemoveWindowSubclass(h,Some(editor_context_subclass),id);}
    DefSubclassProc(h,m,wv,lv)
}
fn child(parent:H,class:&str,title:&str,id:u16,style:u32)->H{
    unsafe{
        let h=CreateWindowExW(0,w(class).as_ptr(),w(title).as_ptr(),WS_CHILD|WS_CLIPSIBLINGS|(style&!WS_VISIBLE),0,0,10,10,parent,id as usize as H,GetModuleHandleW(ptr::null()),NULL);
        if !h.is_null()&&class=="BUTTON"&&style&15==BS_OWNERDRAW{SetWindowSubclass(h,Some(button_paint_subclass),1,0);}
        h
    }
}
fn theme_editor(h:H,dark:bool){
    // DarkMode_Explorer is best-effort; Windows may retain its system scrollbar.
    unsafe{SetWindowTheme(h,w(if dark{"DarkMode_Explorer"}else{"Explorer"}).as_ptr(),ptr::null());}
}
fn child_rect(h:H,parent:H)->Rect{
    let mut r=Rect::default();
    unsafe{GetWindowRect(h,&mut r);MapWindowPoints(NULL,parent,(&mut r as *mut Rect).cast(),2);}
    r
}
fn mv(h:H,x:i32,y:i32,width:i32,height:i32){
    unsafe{
        if h.is_null(){return;}
        let parent=GetParent(h);let old=child_rect(h,parent);
        let width=width.max(0);let height=height.max(0);
        if old.left==x&&old.top==y&&old.right-old.left==width&&old.bottom-old.top==height{return;}
        let visible=GetWindowLongW(h,-16)as u32&WS_VISIBLE!=0;
        SetWindowPos(h,NULL,x,y,width,height,0x0004|0x0010|0x0100|0x0008);
        if visible{
            InvalidateRect(parent,&old,0);
            let new=Rect{left:x,top:y,right:x+width,bottom:y+height};
            InvalidateRect(parent,&new,0);InvalidateRect(h,ptr::null(),0);
        }
    }
}
fn show(h:H,on:bool){
    unsafe{
        if h.is_null(){return;}
        let visible=(GetWindowLongW(h,-16)as u32&WS_VISIBLE)!=0;
        if visible==on{return;}
        let parent=GetParent(h);let rect=child_rect(h,parent);
        SetWindowPos(h,NULL,0,0,0,0,0x0001|0x0002|0x0004|0x0010|0x0008|if on{0x0040}else{0x0080});
        InvalidateRect(parent,&rect,0);
        if on{InvalidateRect(h,ptr::null(),0);}
    }
}
fn dialog(h:H,save:bool,initial:Option<&Path>)->Option<PathBuf>{unsafe{let mut b=vec![0u16;32768];if let Some(p)=initial{let v:Vec<u16>=p.as_os_str().encode_wide().collect();if v.len()<b.len(){b[..v.len()].copy_from_slice(&v);}}let filter=w("Text documents (*.txt)\0*.txt\0Markdown (*.md)\0*.md\0All files (*.*)\0*.*\0");let ext=w("txt");let mut o:OpenFileName=std::mem::zeroed();o.size=size_of::<OpenFileName>()as u32;o.owner=h;o.filter=filter.as_ptr();o.filter_index=3;o.file=b.as_mut_ptr();o.max_file=b.len()as u32;o.def_ext=ext.as_ptr();o.flags=0x80000|0x800|0x8|if save{2}else{0x1000};let ok=if save{GetSaveFileNameW(&mut o)}else{GetOpenFileNameW(&mut o)};if ok==0{let e=CommDlgExtendedError();if e!=0{error(h,format!("File dialog error: {e}"));}return None;}let n=b.iter().position(|&x|x==0).unwrap_or(b.len());Some(PathBuf::from(std::ffi::OsString::from_wide(&b[..n])))}}
fn selection(h:H)->(usize,usize){
    let(mut a,mut b)=(0u32,0u32);send(h,EM_GETSEL,&mut a as *mut _ as W,&mut b as *mut _ as L);
    if rich(h){let units=rich_units(h);(text_offsets::to_document(&units,a as usize),text_offsets::to_document(&units,b as usize))}else{(a as usize,b as usize)}
}
fn set_selection(h:H,a:usize,b:usize){
    if rich(h){let units=rich_units(h);send(h,EM_SETSEL,text_offsets::to_native(&units,a),text_offsets::to_native(&units,b)as L);}
    else{send(h,EM_SETSEL,a,b as L);}
}
fn select(h:H,a:usize,b:usize){set_selection(h,a,b);send(h,EM_SCROLLCARET,0,0);}
fn replace_selection(h:H,s:&str){send(h,EM_REPLACESEL,1,w(s).as_ptr()as L);if rich(h){mark_edit(h);}}
// Count document lines, not the EDIT control's soft-wrapped display lines.
fn logical_position(s:&str,offset:usize)->(usize,usize){
    let mut line=1;let mut col=1;let mut used=0;let mut cr=false;
    for c in s.chars(){
        if used>=offset{break;}
        if c=='\r'{line+=1;col=1;cr=true;used+=1;}
        else if c=='\n'{if !cr{line+=1;col=1;used+=2;}else{used+=1;}cr=false;}
        else{cr=false;let n=c.len_utf16();used+=n;col+=n;}
    }
    (line,col)
}
fn utf16_slice(s:&str,a:usize,b:usize)->String{let v:Vec<u16>=s.encode_utf16().collect();String::from_utf16_lossy(&v[a.min(v.len())..b.max(a).min(v.len())])}
thread_local!{static TEST_ROOT:RefCell<Option<PathBuf>>=const{RefCell::new(None)};static PAINT_PENDING:Cell<bool>=const{Cell::new(false)};static WHEEL_STATE:RefCell<(H,bool,WheelAccumulator)>=const{RefCell::new((NULL,false,WheelAccumulator::new()))};static TAB_WHEEL:RefCell<WheelAccumulator>=const{RefCell::new(WheelAccumulator::new())};static LAYOUT_PENDING:Cell<bool>=const{Cell::new(false)};static DPI_PENDING:Cell<bool>=const{Cell::new(false)};static STATUS_VALUES:RefCell<[String;4]>=RefCell::new(std::array::from_fn(|_|String::new()));}
thread_local!{static WORKSPACE:RefCell<Option<String>>=const{RefCell::new(None)};}
fn primary_session_path()->Option<PathBuf>{if let Some(p)=TEST_ROOT.with(|r|r.borrow().clone()){return Some(p.join("session.bin"));}std::env::var_os("LOCALAPPDATA").map(|p|PathBuf::from(p).join("ZenPad").join("session.bin"))}
fn workspace_root()->Option<PathBuf>{primary_session_path().map(|p|p.with_file_name("workspaces"))}
fn valid_workspace(id:&str)->bool{
    let Some((pid,stamp))=id.split_once('-')else{return false;};
    !pid.is_empty()&&!stamp.is_empty()&&pid.bytes().all(|c|c.is_ascii_digit())&&stamp.bytes().all(|c|c.is_ascii_digit())&&pid.parse::<u32>().is_ok()&&stamp.parse::<u128>().is_ok()
}
fn secondary()->bool{WORKSPACE.with(|v|v.borrow().is_some())}
fn session_path()->Option<PathBuf>{
    if let Some(id)=WORKSPACE.with(|v|v.borrow().clone()){return workspace_root().map(|p|p.join(id).join("session.bin"));}
    primary_session_path()
}
fn create_workspace(session:&Session)->std::io::Result<String>{
    let root=workspace_root().ok_or_else(||std::io::Error::other("Recovery directory unavailable"))?;
    std::fs::create_dir_all(&root)?;
    let id=format!("{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
    let dir=root.join(&id);std::fs::create_dir(&dir)?;
    core::atomic_write(&dir.join("session.bin"),&session.serialize()?)?;
    Ok(id)
}
fn launch_workspace(id:&str)->std::io::Result<()>{
    if !valid_workspace(id){return Err(std::io::Error::other("Invalid workspace"));}
    std::process::Command::new(std::env::current_exe()?).args(["--workspace",id]).spawn()?;Ok(())
}
fn secondary_open()->bool{unsafe{!FindWindowW(w("ZenPad.Native.Secondary").as_ptr(),ptr::null()).is_null()}}
fn request_update(manual:bool){
    if secondary(){if manual{update::open_releases();}return;}
    update::check(manual);
}
struct App{hwnd:H,s:Session,editors:Vec<H>,tab_strip:H,settings_rows:Vec<H>,settings_open:bool,settings_offset:usize,theme:u8,font_style:u8,custom_font:Option<String>,format_default:bool,recent_paths:Vec<PathBuf>,buttons:Vec<(u16,H)>,status:Vec<H>,scrollbar:H,hscroll:H,glass:bool,find:H,replacement:H,goto:H,find_mode:u8,offset:usize,font:H,ui_font:H,brush:H,bar_brush:H,changed:bool,last_status:String,character_count:usize,line_index:Option<text_offsets::LineIndex>,last_backup:Option<std::time::Instant>,ticks:u32,baseline:Vec<Option<u64>>}
thread_local!{static APP:RefCell<Option<App>>=const{RefCell::new(None)}; static PENDING_PATHS:RefCell<Vec<PathBuf>>=const{RefCell::new(Vec::new())};}
// Painting must remain available during synchronous child notifications, even
// when APP is already mutably borrowed by SetWindowTextW or MoveWindow.
#[derive(Clone,Copy)]
struct Palette { dark:bool, backdrop:bool, editor:H, bar:H }
impl Palette {
    fn bg(self)->u32{if self.dark{color(32,35,42)}else{color(252,253,255)}}
    fn bar(self)->u32{if self.dark{color(27,31,39)}else{color(237,242,249)}}
    fn top(self)->u32{match(self.dark,self.backdrop){(true,true)=>color(25,30,41),(true,false)=>color(19,23,32),(false,true)=>color(223,233,244),(false,false)=>color(235,238,243)}}
    fn fg(self)->u32{if self.dark{color(239,243,250)}else{color(29,38,52)}}
    fn muted(self)->u32{if self.dark{color(178,190,207)}else{color(80,95,115)}}
    fn divider(self)->u32{if self.dark{color(57,66,81)}else{color(208,218,231)}}
    fn thumb(self,hover:bool)->u32{
        if self.dark{if hover{color(146,163,190)}else{color(100,114,139)}}
        else if hover{color(110,130,158)}else{color(157,174,195)}
    }
}
thread_local!{
    static PALETTE:Cell<Palette>=const{Cell::new(Palette{dark:true,backdrop:false,editor:NULL,bar:NULL})};
    static SCROLL_VIEW:Cell<ScrollView>=const{Cell::new(ScrollView{editor:NULL,model:ScrollModel{lines:0,page:1,first:0}})};
    static SCROLL_HOVER:Cell<bool>=const{Cell::new(false)};
    static SCROLL_DRAG:Cell<Option<i32>>=const{Cell::new(None)};
}
fn palette()->Palette{PALETTE.with(Cell::get)}

fn pref_path(name:&str)->Option<PathBuf>{primary_session_path().map(|p|p.with_file_name(name))}
fn pref(name:&str,default:u8,max:u8)->u8{pref_path(name).and_then(|p|core::read_limited(&p,8).ok()).and_then(|b|b.first().copied()).filter(|&v|v<=max).unwrap_or(default)}
fn search_options()->search::Options{search::Options{match_case:pref("match-case",1,1)!=0,whole_word:pref("whole-word",0,1)!=0}}
fn read_font_name()->Option<String>{let bytes=core::read_limited(&pref_path("font-name")?,256).ok()?;let s=String::from_utf8(bytes).ok()?;if s.is_empty()||s.contains('\0')||s.encode_utf16().count()>31{None}else{Some(s)}}
fn write_blob_pref(name:&str,value:&[u8])->std::io::Result<()>{let p=pref_path(name).ok_or_else(||std::io::Error::other("Settings directory unavailable"))?;std::fs::create_dir_all(p.parent().unwrap())?;core::atomic_write(&p,value)}
fn read_recent()->Vec<PathBuf>{pref_path("recent-files.bin").and_then(|p|core::read_limited(&p,300000).ok()).map(|b|recent::decode(&b)).unwrap_or_default()}
fn write_pref(name:&str,v:u8)->std::io::Result<()>{let p=pref_path(name).ok_or_else(||std::io::Error::other("Settings directory unavailable"))?;std::fs::create_dir_all(p.parent().unwrap())?;core::atomic_write(&p,&[v])}
#[link(name="advapi32")]extern "system"{fn RegGetValueW(h:H,sub:*const u16,value:*const u16,flags:u32,kind:*mut u32,data:*mut c_void,size:*mut u32)->i32;}
fn system_dark()->bool{unsafe{let mut value=0u32;let mut size=4u32;let result=RegGetValueW((-2147483647isize)as H,w("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize").as_ptr(),w("AppsUseLightTheme").as_ptr(),0x10,ptr::null_mut(),(&mut value as *mut u32).cast(),&mut size);result!=0||value==0}}
fn glass_path()->Option<PathBuf>{pref_path("glass-off")}
fn glass_enabled()->bool{glass_path().is_none_or(|p|!p.exists())}
fn save_glass_preference(enabled:bool)->std::io::Result<()>{
    let Some(path)=glass_path()else{return Err(std::io::Error::other("Local settings directory unavailable"))};
    if enabled {
        match std::fs::remove_file(path){
            Ok(())=>Ok(()),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),
            Err(e)=>Err(e)
        }
    }else{
        if let Some(parent)=path.parent(){std::fs::create_dir_all(parent)?;}
        std::fs::write(path,b"opaque\n")
    }
}

// Keep one owner for caption rendering. Avoid extended native DWM frames,
// which can draw a second caption over the custom controls.
thread_local!{static NATIVE_FRAME:Cell<bool>=const{Cell::new(false)};}
fn native_frame()->bool{NATIVE_FRAME.with(Cell::get)}
fn apply_backdrop(hwnd:H,enabled:bool,_dpi:i32)->bool{
    if native_frame(){
        unsafe{
            let policy=0i32;DwmSetWindowAttribute(hwnd,2,(&policy as *const i32).cast(),4);
            let border=0xffffffffu32;DwmSetWindowAttribute(hwnd,34,(&border as *const u32).cast(),4);
            let kind=if enabled{2i32}else{1i32};
            let ok=DwmSetWindowAttribute(hwnd,38,(&kind as *const i32).cast(),4)>=0;
            let opaque=Margins{left:0,right:0,top:0,bottom:0};DwmExtendFrameIntoClientArea(hwnd,&opaque);
            return enabled&&ok;
        }
    }
    unsafe{
        let none=1i32;
        let disabled=2i32;
        DwmSetWindowAttribute(hwnd,38,&none as *const _ as *const c_void,4);
        DwmSetWindowAttribute(hwnd,2,&disabled as *const _ as *const c_void,4);
        let border=0xfffffffeu32;DwmSetWindowAttribute(hwnd,34,(&border as *const u32).cast(),4);
        let opaque=Margins{left:0,right:0,top:0,bottom:0};
        DwmExtendFrameIntoClientArea(hwnd,&opaque);
    }
    enabled
}
const SETTINGS:&[(&str,&str)]=&[("App theme","Appearance · System, light or dark"),("Glass appearance","Layered tint or system Mica caption"),("Font family","Text formatting · Select font"),("Font style","Regular, bold or italic"),("Font size +","Increase editor text size"),("Font size −","Decrease editor text size"),("Word wrap","Fit text within the window"),("Formatting","Show Markdown formatting tools"),("When ZenPad starts","Restore previous session or start fresh"),("Import from Windows Notepad","Read open tabs and unsaved changes"),("Check for updates","GitHub releases · current version"),("Spell check","Enable spelling suggestions"),("Autocorrect","Correct supported words as you type"),("Spelling language","Windows dictionary · System, US or UK English"),("Recent files","Remember recently opened or saved paths"),("System title bar","Native Snap Layouts and Mica caption · restart required")];
fn onoff(v:bool)->String{if v{"On"}else{"Off"}.into()}
thread_local!{static SETTINGS_VISIBLE:Cell<bool>=const{Cell::new(false)};}
fn paint_chrome(hwnd:H,dc:H,p:Palette){
    let mut r=Rect::default();
    unsafe{GetClientRect(hwnd,&mut r);}
    let dpi=unsafe{GetDpiForWindow(hwnd).max(96)}as i32;
    let scale=|n:i32|n*dpi/96;
    if !p.editor.is_null(){unsafe{FillRect(dc,&r,p.editor);}}else{paint(dc,r,p.bg());}
    paint(dc,Rect{left:0,top:0,right:r.right,bottom:scale(40)},p.top());
    if SETTINGS_VISIBLE.with(Cell::get){
        let font=unsafe{CreateFontW(-scale(34),0,0,0,600,0,0,0,1,0,0,5,0,w("Segoe UI").as_ptr())};
        draw_label(dc,font,"Settings",Rect{left:scale(48),top:scale(49),right:r.right-scale(48),bottom:scale(99)},p.fg(),false);
        unsafe{if !font.is_null(){DeleteObject(font);}}
        return;
    }
    paint(dc,Rect{left:0,top:scale(40),right:r.right,bottom:scale(76)},p.bar());
    paint_search_panel(dc,p,r.right,scale(76));
    paint(dc,Rect{left:0,top:r.bottom-scale(30),right:r.right,bottom:r.bottom},p.bar());
    paint_status(hwnd,dc,p,r);
    for y in [scale(76)-1,r.bottom-scale(30)]{
        paint(dc,Rect{left:0,top:y,right:r.right,bottom:y+1},p.divider());
    }
    unsafe{
        let icon=LoadIconW(GetModuleHandleW(ptr::null()),101usize as *const u16);
        if !icon.is_null(){DrawIconEx(dc,scale(14),scale(10),icon,scale(20),scale(20),0,NULL,3);}
    }
}

struct SearchPanel{mode:u8,dpi:i32,font:H,feedback:String}
thread_local!{static SEARCH_PANEL:RefCell<SearchPanel>=const{RefCell::new(SearchPanel{mode:0,dpi:96,font:NULL,feedback:String::new()})};}
fn panel_height(mode:u8)->i32{match mode{1=>118,3=>90,2=>158,_=>0}}
struct SearchGeometry{input:Rect,replacement:Rect,previous:Rect,next:Rect,replace_one:Rect,replace_all:Rect,close:Rect,match_case:Rect,whole_word:Rect}
fn search_geometry(width:i32,dpi:i32,mode:u8)->SearchGeometry{
    let s=|n:i32|n*dpi/96;let right=width-s(14);let left=s(14);let close=Rect{left:right-s(32),right,top:s(5),bottom:s(31)};
    let rect=|l:i32,r:i32,y:i32|Rect{left:l,top:s(y),right:r,bottom:s(y+34)};
    let next=rect(right-s(106),right,34);let previous=rect(next.left-s(98),next.left-s(6),34);
    let input=rect(left,if mode==3{next.left-s(8)}else{previous.left-s(8)},34);
    let replace_all=rect(right-s(106),right,74);let replace_one=rect(replace_all.left-s(98),replace_all.left-s(6),74);
    let replacement=rect(left,replace_one.left-s(8),74);
    let options_y=if mode==2{114}else{74};let whole_word=rect(right-s(106),right,options_y);let match_case=rect(whole_word.left-s(98),whole_word.left-s(6),options_y);
    SearchGeometry{input,replacement,previous,next,replace_one,replace_all,close,match_case,whole_word}
}
fn paint_search_panel(dc:H,p:Palette,width:i32,y:i32){
    SEARCH_PANEL.with(|v|{let Ok(v)=v.try_borrow()else{return;};if v.mode==0{return;}
        let s=|n:i32|n*v.dpi/96;let g=search_geometry(width,v.dpi,v.mode);let h=s(panel_height(v.mode));
        paint(dc,Rect{left:0,top:y,right:width,bottom:y+h},p.bar());
        draw_label(dc,v.font,match v.mode{1=>"Find text",2=>"Find and replace",_=>"Go to line"},Rect{left:s(14),top:y+s(3),right:width-s(52),bottom:y+s(32)},p.fg(),false);
        for(r,visible)in [(g.input,true),(g.replacement,v.mode==2)]{if !visible{continue;}let r=Rect{top:y+r.top,bottom:y+r.bottom,..r};rounded(dc,r,p.divider(),s(8));rounded(dc,Rect{left:r.left+1,top:r.top+1,right:r.right-1,bottom:r.bottom-1},p.bg(),s(7));}
        draw_label(dc,v.font,&v.feedback,Rect{left:s(16),top:y+h-s(21),right:if matches!(v.mode,1|2){g.match_case.left-s(8)}else{width-s(16)},bottom:y+h-s(2)},p.muted(),false);
        paint(dc,Rect{left:0,top:y+h-1,right:width,bottom:y+h},p.divider());
    });
}
fn paint_status(hwnd:H,dc:H,p:Palette,r:Rect){
    let dpi=unsafe{GetDpiForWindow(hwnd).max(96)}as i32;
    let sc=|n:i32|n*dpi/96;
    let y=r.bottom-sc(30);let right=r.right;
    let positions=[(sc(14),sc(112)),(sc(130),sc(155)),(sc(291),(right-sc(625)).max(sc(50))),(right-sc(322),sc(70))];
    paint(dc,Rect{left:0,top:y,right,bottom:r.bottom},p.bar());
    let font=TAB_FRAME.with(|v|v.try_borrow().ok().map(|f|f.font).unwrap_or(NULL));
    let font=if font.is_null(){unsafe{GetStockObject(17)}}else{font};
    STATUS_VALUES.with(|v|{if let Ok(v)=v.try_borrow(){for (i,(x,width)) in positions.into_iter().enumerate(){
        draw_label(dc,font,&v[i],Rect{left:x,top:y,right:(x+width).min(right-sc(250)),bottom:r.bottom},p.muted(),false);
    }}});
}
fn hash(bytes:&[u8])->u64{use std::hash::{Hash,Hasher};let mut h=std::collections::hash_map::DefaultHasher::new();bytes.hash(&mut h);h.finish()}
impl App{
    fn new(hwnd:H)->Self{let mut s=Session::default();if let Some(p)=session_path(){match recovery::load(&p){Ok(loaded)=>{if let Some(old)=loaded.session{s=old;if !s.restore{s.docs=vec![Document::default()];s.active=0;}}if loaded.fallback{ask(hwnd,"The previous validated recovery snapshot was restored. Some recent edits may not be present.",0x40);}else if loaded.quarantined>0{error(hwnd,"Recovery was damaged. Invalid snapshots were preserved as .bak files; a fresh session will open.");}},Err(e)=>{error(hwnd,format!("Recovery could not be safely opened. No recovery data was replaced. {e}"));std::process::exit(1);}}}let baseline=s.docs.iter().map(|d|if d.dirty{None}else{d.path.as_ref().and_then(|p|core::read_limited(p,MAX_FILE).ok()).filter(|b|core::decode(b).is_ok_and(|(t,_)|t==d.text)).map(|b|hash(&b))}).collect();let theme=pref("theme",if s.dark{2}else{1},2);if theme==0{s.dark=system_dark();}let mut a=Self{hwnd,s,editors:vec![],tab_strip:NULL,settings_rows:vec![],settings_open:false,settings_offset:0,theme,font_style:pref("font-style",0,3),custom_font:read_font_name(),format_default:pref("formatting",1,1)!=0,recent_paths:if pref("recent-files",1,1)!=0{read_recent()}else{Vec::new()},buttons:vec![],status:vec![],scrollbar:NULL,hscroll:NULL,glass:glass_enabled(),find:NULL,replacement:NULL,goto:NULL,find_mode:0,offset:0,font:NULL,ui_font:NULL,brush:NULL,bar_brush:NULL,changed:false,last_status:String::new(),character_count:0,line_index:None,last_backup:None,ticks:0,baseline};a.fonts();for i in 0..a.s.docs.len(){a.add_editor(i);}for (id,label) in [(FILEMENU,"File"),(EDITMENU,"Edit"),(VIEWMENU,"View"),(WRITING_MENU,"Writing tools"),(H1,"H1"),(LIST,"List"),(BOLD,"B"),(ITALIC,"I"),(STRIKE,"S̶"),(LINK,"Link"),(TABLE,"Table"),(SETMENU,"Settings"),(SETTINGS_BACK,"Back"),(SETTINGS_UP,"Previous settings"),(SETTINGS_DOWN,"More settings"),(MINIMIZE,"Minimize window"),(MAXIMIZE,"Maximize or restore window"),(WINDOW_CLOSE,"Close window"),(TAB_PREV,"‹"),(TAB_NEXT,"›"),(NEW,"+"),(CLOSE,"×"),(FINDPREV,"Previous"),(FINDNEXT,"Next"),(MATCH_CASE,"Match case"),(WHOLE_WORD,"Whole word"),(GOTO_ACTION,"Go to line"),(REPLACEONE,"Replace"),(REPLACEALL,"Replace all"),(HIDEFIND,"×"),(ENC,"UTF-8"),(EOL,"Windows (CRLF)")]{let h=child(hwnd,"BUTTON",label,id,WS_VISIBLE|WS_TABSTOP|BS_OWNERDRAW);send(h,WM_SETFONT,a.ui_font as W,0);a.buttons.push((id,h));}a.find=child(hwnd,"EDIT","",ID_FIND,WS_TABSTOP|0x80);a.replacement=child(hwnd,"EDIT","",ID_REPLACE,WS_TABSTOP|0x80);a.goto=child(hwnd,"EDIT","",ID_GOTO,WS_TABSTOP|0x80);
    for(h,label,limit)in [(a.find,"Find text",4096),(a.replacement,"Replace with",4096),(a.goto,"Line number",12)]{
        send(h,WM_SETFONT,a.ui_font as W,0);theme_editor(h,a.s.dark);send(h,0xd3,3,(8usize|(8usize<<16))as L);send(h,EM_SETLIMITTEXT,limit,0);send(h,0x1501,1,w(label).as_ptr()as L);
    }for i in 0..4{let h=child(hwnd,"STATIC","",ID_STATUS+i,WS_VISIBLE|WS_CLIPSIBLINGS);send(h,WM_SETFONT,a.ui_font as W,0);a.status.push(h);}a.scrollbar=child(hwnd,"ZenPad.Scrollbar","",ID_SCROLL,WS_VISIBLE|WS_CLIPSIBLINGS);a.hscroll=child(hwnd,"ZenPad.Scrollbar","",ID_HSCROLL,WS_CLIPSIBLINGS);a.tab_strip=child(hwnd,"ZenPad.TabStrip","Document tabs",ID_TAB_STRIP,WS_TABSTOP|WS_CLIPSIBLINGS);a.create_settings();a.rebuild_tabs();a.activate(a.s.active);a
    }
    fn dpi(&self)->i32{unsafe{GetDpiForWindow(self.hwnd).max(96)as i32}}
    fn font_name(&self)->&str{self.custom_font.as_deref().unwrap_or(if self.s.mono{"Consolas"}else{"Segoe UI"})}
    fn choose_font(&mut self){
        let mut lf:LogFont=unsafe{std::mem::zeroed()};
        lf.height=-(self.s.font_size as i32)*self.dpi()/72;lf.weight=if self.font_style&1!=0{700}else{400};lf.italic=u8::from(self.font_style&2!=0);lf.charset=1;
        for(i,c)in self.font_name().encode_utf16().take(31).enumerate(){lf.face[i]=c;}
        let mut cf:ChooseFont=unsafe{std::mem::zeroed()};
        cf.size=size_of::<ChooseFont>()as u32;cf.owner=self.hwnd;cf.log_font=&mut lf;cf.flags=0x1|0x40|0x2000|0x10000|0x01000000;cf.min=8;cf.max=36;cf.point_size=self.s.font_size as i32*10;
        if unsafe{ChooseFontW(&mut cf)}==0{let e=unsafe{CommDlgExtendedError()};if e!=0{error(self.hwnd,format!("Font dialog error: {e}"));}return;}
        let name=String::from_utf16_lossy(&lf.face[..lf.face.iter().position(|&c|c==0).unwrap_or(32)]);
        if name.is_empty()||name.encode_utf16().count()>31{return;}
        let style=u8::from(lf.weight>=600)|if lf.italic!=0{2}else{0};
        if let Err(e)=write_blob_pref("font-name",name.as_bytes()).and_then(|_|write_pref("font-style",style)){error(self.hwnd,e);return;}
        self.custom_font=Some(name);self.font_style=style;self.s.font_size=((cf.point_size+5)/10).clamp(8,36)as u16;self.fonts();self.changed=true;self.persist(false);
    }
    fn toggle_mono(&mut self){
        if let Err(e)=write_blob_pref("font-name",b""){error(self.hwnd,e);return;}
        self.custom_font=None;self.s.mono=!self.s.mono;self.fonts();
    }
    fn save_recent(&self){if let Err(e)=write_blob_pref("recent-files.bin",&recent::encode(&self.recent_paths)){error(self.hwnd,e);}}
    fn remember(&mut self,path:&Path){
        if pref("recent-files",1,1)==0{return;}
        recent::record(&mut self.recent_paths,path);self.save_recent();
    }
    fn page_setup(&mut self){
        let(mode,names)=take_printer_handles();
        let mut pd:PageSetup=unsafe{std::mem::zeroed()};pd.size=size_of::<PageSetup>()as u32;pd.owner=self.hwnd;pd.dev_mode=mode;pd.dev_names=names;
        pd.flags=0x2|0x4;pd.margin=page_margins();
        let ok=unsafe{PageSetupDlgW(&mut pd)};store_printer(pd.dev_mode,pd.dev_names);
        if ok!=0{if let Err(e)=save_margins(pd.margin){error(self.hwnd,e);}}
        else{let e=unsafe{CommDlgExtendedError()};if e!=0{error(self.hwnd,format!("Page setup failed: {e}"));}}
    }
    fn print_preview(&mut self){
        self.sync();let source=text(self.editors[self.s.active]);if source.is_empty(){ask(self.hwnd,"There is no text to preview.",0x40);return;}
        let Some(printer)=preview_printer()else{error(self.hwnd,"No printer is available. Install or select a printer in Windows.");return;};
        let Some((area,page))=print_rectangles(printer.dc)else{error(self.hwnd,"Page margins exceed the printable area.");return;};
        let snapshot=Document{text:source,..Document::default()};
        let Some(h)=self.make_editor(&snapshot)else{error(self.hwnd,"Could not prepare preview.");return;};
        rich_proofing(h,false);send(h,0x0443,0,0xffffff);
        let cf=CharFormatW{size:size_of::<CharFormatW>()as u32,mask:0x40000000,effects:0,height:0,offset:0,color:0,charset:1,pitch:0,face:[0;32]};
        send(h,0x0444,0,&cf as *const _ as L);rich_wrap(h,true);
        let result=print_preview_dialog(self.hwnd,h,printer.dc,area,page);
        unsafe{DestroyWindow(h);}if let Err(e)=result{error(self.hwnd,e);}
    }
    fn markdown_preview(&mut self){
        self.sync();let source=text(self.editors[self.s.active]);
        let Some(preview)=markdown::render(&source)else{error(self.hwnd,"Markdown preview is limited to 1 MiB.");return;};
        if let Err(e)=markdown_preview_dialog(self.hwnd,self.font,&preview){error(self.hwnd,e);}
    }
    fn print_document(&mut self){
        if self.settings_open{self.show_settings(false);}
        self.sync();let editor=self.editors[self.s.active];let source=text(editor);if source.is_empty(){ask(self.hwnd,"There is no text to print.",0x40);return;}
        let(a,b)=selection(editor);let mut pd:PrintDialog=unsafe{std::mem::zeroed()};
        pd.size=size_of::<PrintDialog>()as u32;pd.owner=self.hwnd;let(mode,names)=take_printer_handles();pd.dev_mode=mode;pd.dev_names=names;pd.flags=0x100|0x40000|0x8|0x100000|if a==b{4}else{0};pd.min=1;pd.max=u16::MAX;pd.copies=1;
        let ok=unsafe{PrintDlgW(&mut pd)};
        store_printer(pd.dev_mode,pd.dev_names);let resources=PrintResources{dc:pd.dc,mode:NULL,names:NULL};
        if ok==0{let e=unsafe{CommDlgExtendedError()};if e!=0{error(self.hwnd,format!("Print dialog error: {e}"));}return;}
        if resources.dc.is_null(){error(self.hwnd,"No printer was selected.");return;}
        let Some((area,page))=print_rectangles(resources.dc)else{error(self.hwnd,"Printer returned an invalid page size.");return;};
        let body=if pd.flags&1!=0&&a!=b{utf16_slice(&source,a,b)}else{source};
        // Separate invisible print document, black text regardless of theme.
        // Never mutate the active document or its undo history to print.
        let snapshot=Document{text:body,..Document::default()};
        let Some(h)=self.make_editor(&snapshot)else{error(self.hwnd,"Could not prepare print document.");return;};
        rich_proofing(h,false);send(h,0x0443,0,0xffffff);
        let cf=CharFormatW{size:size_of::<CharFormatW>()as u32,mask:0x40000000,effects:0,height:0,offset:0,color:0,charset:1,pitch:0,face:[0;32]};
        send(h,0x0444,0,&cf as *const _ as L);rich_wrap(h,true);
        let result=render_print_pages(h,resources.dc,area,page,&self.s.docs[self.s.active].title());
        unsafe{DestroyWindow(h);}if let Err(e)=result{error(self.hwnd,e);}
    }
    fn new_workspace(&mut self,move_tab:bool){
        self.sync();
        if move_tab&&!self.s.restore{error(self.hwnd,"Enable session restoration before moving a tab to a new window.");return;}
        let i=self.s.active;
        let mut snapshot=Session{dark:self.s.dark,wrap:self.s.wrap,font_size:self.s.font_size,mono:self.s.mono,restore:true,..Session::default()};
        if move_tab{snapshot.docs[0]=self.s.docs[i].clone();}
        let id=match create_workspace(&snapshot){Ok(id)=>id,Err(e)=>{error(self.hwnd,e);return;}};
        if let Err(e)=launch_workspace(&id){error(self.hwnd,format!("Could not open window. The recovery copy is available in Open saved window. {e}"));return;}
        if move_tab{
            // A durable copy is already present, even if the child fails to
            // initialize. Do not ask to save/discard a document during transfer.
            cancel_tab_drag(self.tab_strip);
            unsafe{SetFocus(self.hwnd);}
            let old=self.editors.remove(i);unsafe{DestroyWindow(old);}
            self.s.docs.remove(i);self.baseline.remove(i);
            if self.s.docs.is_empty(){self.s.docs.push(Document::default());self.baseline.push(None);self.add_editor(0);}
            self.s.active=i.min(self.s.docs.len()-1);self.activate(self.s.active);
            if !self.persist(true){error(self.hwnd,"The new window has a recovery copy, but this window's recovery could not be updated. The tab may appear twice after restarting.");}
        }
    }
    fn open_workspace(&mut self){
        let Some(root)=workspace_root()else{return;};
        let Ok(entries)=std::fs::read_dir(root)else{ask(self.hwnd,"No saved windows.",0x40);return;};
        let current=WORKSPACE.with(|v|v.borrow().clone());let mut choices=Vec::new();
        for e in entries.flatten(){
            if !e.file_type().is_ok_and(|t|t.is_dir()&&!t.is_symlink()){continue;}
            let Ok(id)=e.file_name().into_string()else{continue;};if !valid_workspace(&id)||current.as_ref()==Some(&id){continue;}
            let path=e.path().join("session.bin");
            if let Ok(b)=core::read_limited(&path,MAX_SESSION){if let Ok(session)=Session::deserialize(&b){
                let title=session.docs[session.active].title();
                choices.push((id,format!("{} · {} tab(s)",title,session.docs.len())));
            }}
        }
        choices.sort_by(|a,b|b.0.cmp(&a.0));choices.truncate(12);
        if choices.is_empty(){ask(self.hwnd,"No other saved windows.",0x40);return;}
        let items=choices.iter().enumerate().map(|(i,(_,title))|((i+1)as i32,title.clone())).collect();
        let choice=themed_menu(self.hwnd,self.button(FILEMENU),items).unwrap_or(0);
        if choice>0{if let Some((id,_))=choices.get(choice as usize-1){if let Err(e)=launch_workspace(id){error(self.hwnd,e);}}}
    }
    fn open_recent(&mut self){
        if pref("recent-files",1,1)==0{ask(self.hwnd,"Recent files are disabled in Settings.",0x40);return;}
        if self.recent_paths.is_empty(){ask(self.hwnd,"No recent files yet.",0x40);return;}
        let mut items:Vec<(i32,String)>=self.recent_paths.iter().enumerate().map(|(i,p)|((i+1)as i32,p.to_string_lossy().chars().filter(|c|!c.is_control()).collect())).collect();
        items.push((99,"Clear recent files".into()));
        let choice=themed_menu(self.hwnd,self.button(FILEMENU),items).unwrap_or(0);
        if choice==99{self.recent_paths.clear();self.save_recent();}else if choice>0{if let Some(p)=self.recent_paths.get(choice as usize-1).cloned(){self.open(p);}}
    }
    fn fonts(&mut self) {
        LINE_METRIC.with(|v|v.set((NULL,0,0)));
        unsafe {
            let dpi=self.dpi();
            let style=self.font_style;let make=|size:i32,name:&str,weight:i32,italic:u32|CreateFontW(-size*dpi/72,0,0,0,weight,italic,0,0,1,0,0,5,0,w(name).as_ptr());
            let old_font=self.font;let old_ui=self.ui_font;
            let old_brushes=[self.brush,self.bar_brush];
            self.font=make(self.s.font_size as i32,self.font_name(),if style&1!=0{700}else{400},u32::from(style&2!=0));
            self.ui_font=make(10,"Segoe UI",400,0);if self.ui_font.is_null(){self.ui_font=old_ui;}
            let dark=self.s.dark as i32;
            DwmSetWindowAttribute(self.hwnd,20,&dark as *const _ as *const c_void,4);
            let rounded=2i32;
            DwmSetWindowAttribute(self.hwnd,33,&rounded as *const _ as *const c_void,4);
            let mut p=Palette{dark:self.s.dark,backdrop:apply_backdrop(self.hwnd,self.glass,dpi),editor:NULL,bar:NULL};
            self.brush=CreateSolidBrush(p.bg());
            self.bar_brush=CreateSolidBrush(p.bar());
            p.editor=self.brush;p.bar=self.bar_brush;
            PALETTE.with(|cell|cell.set(p));
            // Publish the new brushes before any child control repaints.
            for &h in &self.editors{theme_editor(h,self.s.dark);send(h,WM_SETFONT,self.font as W,0);rich_colors(h);}
            for h in [self.find,self.replacement,self.goto]{if !h.is_null(){theme_editor(h,self.s.dark);send(h,WM_SETFONT,self.ui_font as W,0);InvalidateRect(h,ptr::null(),0);}}
            for &h in self.settings_rows.iter().chain(self.status.iter()).chain(self.buttons.iter().map(|(_,h)|h)){send(h,WM_SETFONT,self.ui_font as W,0);}
            TAB_FRAME.with(|v|v.borrow_mut().font=self.ui_font);SEARCH_PANEL.with(|v|v.borrow_mut().font=self.ui_font);
            if !old_ui.is_null()&&old_ui!=self.ui_font{DeleteObject(old_ui);}
            if !old_font.is_null(){DeleteObject(old_font);}
            for brush in old_brushes{if !brush.is_null(){DeleteObject(brush);}}
            InvalidateRect(self.hwnd,ptr::null(),1);
            for &h in self.settings_rows.iter().chain(self.editors.iter()).chain(self.status.iter()){
                InvalidateRect(h,ptr::null(),1);
            }
            for &(_,h) in &self.buttons{InvalidateRect(h,ptr::null(),1);}
            if !self.scrollbar.is_null(){InvalidateRect(self.scrollbar,ptr::null(),0);}
            if !self.hscroll.is_null(){InvalidateRect(self.hscroll,ptr::null(),0);}
            if !self.tab_strip.is_null(){InvalidateRect(self.tab_strip,ptr::null(),0);}
            HORIZ_MEASURE.with(|v|v.set(HorizontalMeasure::default()));
        }
    }
    fn bar_bg(&self)->u32{palette().bar()}
    fn top_bg(&self)->u32{palette().top()}
    fn fg(&self)->u32{palette().fg()}
    fn muted(&self)->u32{palette().muted()}
    fn divider(&self)->u32{palette().divider()}
    fn make_editor(&self,doc:&Document)->Option<H>{
        let style=WS_TABSTOP|WS_CLIPSIBLINGS|ES_MULTILINE|ES_AUTOVSCROLL|ES_WANTRETURN|0x100|0x8|if self.s.wrap{0}else{ES_AUTOHSCROLL};
        let h=child(self.hwnd,"RICHEDIT50W","",ID_EDITOR,style);if h.is_null(){return None;}
        // Plain text storage prevents pasted rich formatting and OLE content
        // from changing document semantics. Multi-level undo is enabled.
        if send(h,0x0459,1|8|32,0)!=0||unsafe{SetWindowSubclass(h,Some(editor_context_subclass),2,0)}==0{unsafe{DestroyWindow(h);}return None;}
        send(h,0x0435,0,(MAX_FILE*2)as L); // EM_EXLIMITTEXT
        send(h,0x0452,100,0); // EM_SETUNDOLIMIT
        send(h,WM_SETFONT,self.font as W,0);
        theme_editor(h,self.s.dark);rich_colors(h);rich_wrap(h,self.s.wrap);
        let expected=core::normalize(&doc.text,Ending::CrLf);
        if unsafe{SetWindowTextW(h,w(&expected).as_ptr())}==0||text(h)!=expected{unsafe{DestroyWindow(h);}return None;}
        rich_proofing(h,pref("spell-check",1,1)!=0&&!doc.markdown);
        send(h,0x0445,0,1|4); // ENM_CHANGE | ENM_SCROLL
        send(h,0x00cd,0,0); // EM_EMPTYUNDOBUFFER
        Some(h)
    }
    fn add_editor(&mut self,i:usize){
        let h=self.make_editor(&self.s.docs[i]).unwrap_or_else(||{
            error(self.hwnd,"Windows could not create or load an editor control. Existing recovery files were preserved.");
            std::process::exit(1);
        });
        self.editors.insert(i,h);
    }
    fn button(&self,id:u16)->H{self.buttons.iter().find(|(x,_)|*x==id).map(|(_,h)|*h).unwrap_or(NULL)}
    // Reuse slot controls rather than destroying buttons during click/paint.
    fn rebuild_tabs(&mut self){self.layout();}
    fn create_settings(&mut self){
        for (i,label) in SETTINGS.iter().enumerate(){
            let h=child(self.hwnd,"BUTTON",label.0,ID_SETTING+i as u16,WS_TABSTOP|BS_OWNERDRAW);
            send(h,WM_SETFONT,self.ui_font as W,0);self.settings_rows.push(h);
        }
    }
    // Handle wheel messages once, regardless of which child owns keyboard focus.
    fn wheel(&mut self,wv:W,lv:L){
        let delta=((wv>>16)as u16 as i16)as i32;
        let mut p=Point{x:(lv as u16 as i16)as i32,y:((lv>>16)as u16 as i16)as i32};
        unsafe{ScreenToClient(self.hwnd,&mut p);}
        let dpi=self.dpi();let mut r=Rect::default();unsafe{GetClientRect(self.hwnd,&mut r);}
        if !self.settings_open&&p.y>=0&&p.y<40*dpi/96&&p.x>=44*dpi/96&&p.x<r.right-138*dpi/96{
            let steps=TAB_WHEEL.with(|v|v.borrow_mut().push(delta));
            if steps!=0{self.scroll_tabs(-steps);}
            return;
        }
        let target=if self.settings_open{self.hwnd}else{self.editors.get(self.s.active).copied().unwrap_or(NULL)};
        if target.is_null(){return;}
        let steps=WHEEL_STATE.with(|cell|{
            let mut state=cell.borrow_mut();
            if state.0!=target||state.1!=self.settings_open{*state=(target,self.settings_open,WheelAccumulator::new());}
            state.2.push(delta)
        });
        if steps==0{return;}
        if self.settings_open{
            let mut r=Rect::default();unsafe{GetClientRect(self.hwnd,&mut r);}
            let dpi=self.dpi();
            let visible=((r.bottom-148*dpi/96)/(68*dpi/96).max(1)).max(1)as usize;
            let max=SETTINGS.len().saturating_sub(visible);
            self.settings_offset=(self.settings_offset as i32).saturating_sub(steps).clamp(0,max as i32)as usize;
            self.layout();
        }else{
            let model=read_scroll(target);
            let mut lines=3u32;
            if !TEST_ROOT.with(|r|r.borrow().is_some()){
                unsafe{SystemParametersInfoW(0x68,0,(&mut lines as *mut u32).cast(),0);}
            }
            let per=if lines==u32::MAX{model.page.max(1)}else{lines.min(i32::MAX as u32)as i32};
            let first=model.first.saturating_sub(steps.saturating_mul(per));
            scroll_to(self.scrollbar,ScrollView{editor:target,model},first);
        }
    }
    fn settings_layout(&mut self,width:i32,height:i32){
        let dpi=self.dpi();let sc=|n:i32|n*dpi/96;
        show(self.tab_strip,false);for &h in self.editors.iter().chain(self.status.iter()){show(h,false);}
        show(self.find,false);show(self.replacement,false);show(self.goto,false);show(self.scrollbar,false);show(self.hscroll,false);
        for &(id,h) in &self.buttons{show(h,matches!(id,SETTINGS_BACK|SETTINGS_UP|SETTINGS_DOWN)||(!native_frame()&&matches!(id,MINIMIZE|MAXIMIZE|WINDOW_CLOSE)));}
        mv(self.button(SETTINGS_BACK),sc(42),0,sc(90),sc(40));
        let left=sc(48);let wide=(width-sc(96)).min(sc(800));let top=sc(104);let row=sc(68);
        let visible=((height-top-sc(44))/row).max(1)as usize;
        self.settings_offset=self.settings_offset.min(SETTINGS.len().saturating_sub(visible));
        for(i,&h)in self.settings_rows.iter().enumerate(){
            let yes=i>=self.settings_offset&&i<self.settings_offset+visible;
            show(h,yes);if yes{mv(h,left,top+(i-self.settings_offset)as i32*row,wide,row-sc(6));}
        }
        mv(self.button(SETTINGS_UP),width-sc(106),height-sc(39),sc(42),sc(32));
        mv(self.button(SETTINGS_DOWN),width-sc(58),height-sc(39),sc(42),sc(32));
        show(self.button(SETTINGS_UP),self.settings_offset>0);
        show(self.button(SETTINGS_DOWN),self.settings_offset+visible<SETTINGS.len());
        unsafe{InvalidateRect(self.hwnd,ptr::null(),1);}
    }
    fn show_settings(&mut self,open:bool){
        if open{cancel_tab_drag(self.tab_strip);cancel_tab_animation(self.tab_strip);}
        self.settings_open=open;SETTINGS_VISIBLE.with(|v|v.set(open));
        if open{self.sync();self.settings_offset=0;}
        self.layout();
        unsafe{SetFocus(if open{self.button(SETTINGS_BACK)}else{self.editors[self.s.active]});}
    }
    fn change_theme(&mut self,theme:u8){
        match write_pref("theme",theme){Ok(())=>{self.theme=theme;self.s.dark=match theme{0=>system_dark(),1=>false,_=>true};self.fonts();},Err(e)=>error(self.hwnd,e)}
    }
    fn setting(&mut self,i:usize){
        match i{
            0=>self.change_theme((self.theme+1)%3),
            1=>{let enabled=!self.glass;match save_glass_preference(enabled){Ok(())=>{self.glass=enabled;self.fonts();},Err(e)=>error(self.hwnd,e)}},
            2=>self.choose_font(),
            3=>{let v=(self.font_style+1)%4;match write_pref("font-style",v){Ok(())=>{self.font_style=v;self.fonts();},Err(e)=>error(self.hwnd,e)}},
            4=>{self.s.font_size=if self.s.font_size>=36{8}else{self.s.font_size+1};self.fonts();},
            5=>{self.s.font_size=self.s.font_size.saturating_sub(1).max(8);self.fonts();},
            6=>self.toggle_wrap(),
            7=>{let v=!self.format_default;match write_pref("formatting",v as u8){Ok(())=>self.format_default=v,Err(e)=>error(self.hwnd,e)}},
            8=>{self.s.restore=!self.s.restore;},
            9=>self.import_notepad(false),10=>request_update(true),
            11=>{self.toggle_proofing("spell-check",1);self.refresh_proofing();},12=>self.toggle_proofing("autocorrect",0),13=>{if let Err(e)=write_pref("spelling-language",(pref("spelling-language",0,2)+1)%3){error(self.hwnd,e);}},
            14=>{let enabled=pref("recent-files",1,1)==0;match write_pref("recent-files",enabled as u8){Ok(())=>{if !enabled{self.recent_paths.clear();self.save_recent();}},Err(e)=>error(self.hwnd,e)}},
            15=>{self.toggle_proofing("native-frame",0);ask(self.hwnd,"Restart this window to apply the system title bar setting.",0x40);},
            _=>{}
        }
        self.changed=true;self.layout();
        for &h in &self.settings_rows{unsafe{InvalidateRect(h,ptr::null(),0);}}
        self.persist(false);
    }
    fn setting_value(&self,i:usize)->String{
        match i{
            0=>["System","Light","Dark"][self.theme as usize].into(),
            1=>onoff(self.glass),
            2=>self.font_name().into(),
            3=>["Regular","Bold","Italic","Bold italic"][self.font_style as usize].into(),
            4|5=>format!("{} pt",self.s.font_size),
            6=>onoff(self.s.wrap),
            7=>onoff(self.format_default),
            8=>if self.s.restore{"Previous session"}else{"New session"}.into(),
            9=>"Import…".into(),10=>format!("v{}",env!("CARGO_PKG_VERSION")),
            11=>onoff(pref("spell-check",1,1)!=0),12=>onoff(pref("autocorrect",0,1)!=0),13=>["System","English (US)","English (UK)"][pref("spelling-language",0,2)as usize].into(),14=>onoff(pref("recent-files",1,1)!=0),15=>onoff(pref("native-frame",0,1)!=0),
            _=>String::new()
        }
    }
    fn import_notepad(&mut self,automatic:bool){
        if automatic&&(pref("notepad-import-complete",0,1)!=0||pref("notepad-import-in-progress",0,1)!=0){return;}
        if !automatic&&ask(self.hwnd,"Import the active Windows Notepad session? Close Notepad normally first to flush its latest edits. ZenPad will append recovered documents; no Notepad files will be modified. Re-importing skips identical open documents.",0x34)!=6{return;}
        self.sync();
        let Some(local)=std::env::var_os("LOCALAPPDATA")else{error(self.hwnd,"LocalAppData unavailable");return;};
        let root=TEST_ROOT.with(|r|r.borrow().as_ref().map(|p|p.join("notepad-fixture"))).unwrap_or_else(||PathBuf::from(local).join("Packages").join("Microsoft.WindowsNotepad_8wekyb3d8bbwe").join("LocalState"));
        if let Err(e)=write_pref("notepad-import-in-progress",1){error(self.hwnd,e);return;}
        self.import_notepad_root(&root,automatic);
        if let Err(e)=write_pref("notepad-import-in-progress",0){error(self.hwnd,e);}
    }
    fn import_notepad_root(&mut self,root:&Path,automatic:bool){
        let mut report=match notepad::read_session(root,MAX_TABS){
            Ok(r)=>r,
            Err(e)=>{if !automatic{error(self.hwnd,e);}return;}
        };
        if report.tabs.is_empty()&&report.candidates>0&&!automatic{
            let prompt=format!("No active window records could be decoded. Found {} tab-cache files. Recover valid cached tabs as unsaved copies? Some may be older than the current session.",report.candidates);
            if ask(self.hwnd,&prompt,0x34)==6{
                match notepad::read_session_mode(root,MAX_TABS,true){Ok(r)=>report=r,Err(e)=>{error(self.hwnd,e);return;}}
            }
        }
        if let Some(path)=pref_path("notepad-import-report.txt"){
            let summary=format!("ZenPad {}\nWindow records found: {}\nValid windows: {}\nTab-cache files: {}\nValid recovered tabs: {}\nSkipped records: {}\nFallback: {}\n",env!("CARGO_PKG_VERSION"),report.window_files,report.windows,report.candidates,report.tabs.len(),report.skipped,report.fallback);
            let _=core::atomic_write(&path,summary.as_bytes());
        }
        if report.tabs.is_empty(){if !automatic{ask(self.hwnd,&format!("No compatible tabs recovered. Found {} window records and {} tab-cache files. Close Notepad normally and retry. A counts-only diagnostic is saved in ZenPad's local folder.",report.window_files,report.candidates),0x40);}return;}
        let windows=report.windows;let fallback=report.fallback;
        let mut remaining=MAX_SESSION.saturating_sub(self.s.serialize().map(|b|b.len()).unwrap_or(MAX_SESSION));
        let mut imported=0;let mut skipped=report.skipped;let mut existing=0;let mut active=None;let mut selections=Vec::new();
        // Save an exact pre-import snapshot; no import proceeds if backup fails.
        if let Some(path)=session_path(){
            let backup=path.with_file_name("before-notepad-import.bin");
            let result=(||{std::fs::create_dir_all(path.parent().unwrap())?;let bytes=self.s.serialize()?;if bytes.len()>MAX_SESSION{return Err(std::io::Error::other("Current session exceeds recovery limit"));}core::atomic_write(&backup,&bytes)})();
            if let Err(e)=result{error(self.hwnd,format!("Could not back up current session: {e}"));return;}
        }else{error(self.hwnd,"Session backup directory unavailable");return;}
        for (i,tab) in report.tabs.into_iter().enumerate(){
            if let Some(j)=self.s.docs.iter().position(|d|d.path==tab.doc.path&&core::normalize(&d.text,Ending::CrLf)==core::normalize(&tab.doc.text,Ending::CrLf)){existing+=1;if i==report.active{active=Some(j);}continue;}
            if self.s.docs.len()>=MAX_TABS{skipped+=1;continue;}
            let mut doc=tab.doc;
            let cost=doc.text.len().saturating_add(doc.path.as_ref().map(|p|p.to_string_lossy().len()).unwrap_or(0)).saturating_add(32);
            if cost>remaining{skipped+=1;continue;}
            remaining-=cost;
            if doc.path.as_ref().is_some_and(|p|self.s.docs.iter().any(|d|d.path.as_ref()==Some(p))){doc.path=None;doc.dirty=true;}
            let len=core::normalize(&doc.text,Ending::CrLf).encode_utf16().count();
            let j=self.s.docs.len();
            let Some(editor)=self.make_editor(&doc)else{skipped+=1;continue;};
            self.s.docs.push(doc);self.baseline.push(None);self.editors.push(editor);
            selections.push((j,tab.selection.0.min(len),tab.selection.1.min(len)));
            imported+=1;
            if i==report.active{active=Some(j);}
        }
        if imported>0{
            self.rebuild_tabs();
            for (j,a,b) in selections{select(self.editors[j],a,b);}
            self.show_settings(false);
            self.activate(active.unwrap_or(self.s.docs.len()-1));
            self.s.restore=true;self.changed=true;
            if !self.persist(false){error(self.hwnd,"Imported tabs are open but recovery could not be saved. Save them manually.");return;}
        }
        // Only mark a migration complete after the imported data is durably saved.
        // A missing/unsupported session is retried on a later launch.
        if imported+existing>0&&self.s.restore&&!fallback{
            if let Err(e)=write_pref("notepad-import-complete",1){error(self.hwnd,format!("Could not record migration status: {e}"));}
        }
        if !automatic||imported>0{
            ask(self.hwnd,&format!("Notepad windows found: {windows}\nImported: {imported}\nAlready open: {existing}\nSkipped/unsupported: {skipped}\n\nOriginal Notepad data was not changed. Global Notepad preferences are not imported. You can import again from File."),0x40);
        }
    }
    fn tab_metrics(&self,width:i32)->(usize,i32){
        let dpi=self.dpi();let sc=|n:i32|n*dpi/96;
        // Reserve a dedicated drag region even when many tabs are open.
        let available=(width-sc(138)-sc(72)-sc(144)).max(sc(80));
        let count=((available/sc(115).max(1)).max(1)as usize).min(self.s.docs.len().max(1));
        (count,(available/count as i32).clamp(sc(80),sc(174)))
    }
    fn tab_viewport(&self)->TabViewport{
        let mut r=Rect::default();unsafe{GetClientRect(self.hwnd,&mut r);}
        let(count,_)=self.tab_metrics(r.right);
        TabViewport{total:self.s.docs.len(),visible:count,offset:self.offset}
    }
    fn reorder_tab(&mut self,editor:H,boundary:usize){
        if self.settings_open{return;}
        let Some(from)=self.editors.iter().position(|&h|h==editor)else{return;};
        let Some(to)=tab_destination(self.s.docs.len(),from,boundary)else{return;};
        self.sync();
        if from!=to{
            // Keep the editor HWND and its undo/selection state attached to
            // its document and external-file baseline, in the same order.
            let document=self.s.docs.remove(from);self.s.docs.insert(to,document);
            let editor=self.editors.remove(from);self.editors.insert(to,editor);
            let baseline=self.baseline.remove(from);self.baseline.insert(to,baseline);
        }
        self.activate(to);self.persist(false);
    }
    fn scroll_tabs(&mut self,delta:i32){
        let mut viewport=self.tab_viewport();viewport.scroll(delta);if self.offset!=viewport.offset{self.offset=viewport.offset;let mut r=Rect::default();unsafe{GetClientRect(self.hwnd,&mut r);}self.layout_tabs(r.right);}
    }
    fn reveal_active_tab(&mut self){let mut viewport=self.tab_viewport();viewport.reveal(self.s.active);self.offset=viewport.offset;}
    fn layout_tabs(&mut self,width:i32){
        let dpi=self.dpi();let sc=|n:i32|n*dpi/96;
        let(count,tw)=self.tab_metrics(width);
        self.offset=self.offset.min(self.s.docs.len().saturating_sub(count));
        let visible=self.s.docs.len().saturating_sub(self.offset).min(count);
        let rows=self.s.docs.iter().enumerate().skip(self.offset).take(visible).map(|(i,d)|TabVisual{index:i,editor:self.editors[i],title:d.title(),dirty:d.dirty,active:i==self.s.active}).collect();
        let next=TabFrame{rows,tw,dpi,font:self.ui_font,previous:self.offset>0,next:self.offset+visible<self.s.docs.len()};
        let changed=TAB_FRAME.with(|v|{let mut old=v.borrow_mut();if *old==next{false}else{*old=next;true}});
        mv(self.tab_strip,sc(44),0,(width-sc(44)-sc(138)).max(0),sc(40));
        show(self.tab_strip,true);
        for id in [TAB_PREV,TAB_NEXT,NEW]{show(self.button(id),false);}
        if changed{unsafe{InvalidateRect(self.tab_strip,ptr::null(),0);}}
    }
    fn layout_search(&self,width:i32,y:i32){
        let dpi=self.dpi();let sc=|n:i32|n*dpi/96;let mode=self.find_mode;let g=search_geometry(width,dpi,mode);
        SEARCH_PANEL.with(|p|{let mut p=p.borrow_mut();p.mode=mode;p.dpi=dpi;p.font=self.ui_font;});
        for(h,visible,r)in [(self.find,matches!(mode,1|2),g.input),(self.replacement,mode==2,g.replacement),(self.goto,mode==3,g.input)]{
            if visible{mv(h,r.left+sc(2),y+r.top+sc(6),r.right-r.left-sc(4),sc(22));}show(h,visible);
        }
        for(id,visible,r)in [(FINDPREV,matches!(mode,1|2),g.previous),(FINDNEXT,matches!(mode,1|2),g.next),(GOTO_ACTION,mode==3,g.next),(REPLACEONE,mode==2,g.replace_one),(REPLACEALL,mode==2,g.replace_all),(HIDEFIND,mode!=0,g.close),(MATCH_CASE,matches!(mode,1|2),g.match_case),(WHOLE_WORD,matches!(mode,1|2),g.whole_word)]{
            let h=self.button(id);if visible{mv(h,r.left,y+r.top,r.right-r.left,r.bottom-r.top);}show(h,visible);
        }
    }
    fn panel_feedback(&self,value:&str){
        let changed=SEARCH_PANEL.with(|p|{let mut p=p.borrow_mut();if p.feedback==value{false}else{p.feedback=value.to_owned();true}});
        if changed{let mut r=Rect::default();unsafe{GetClientRect(self.hwnd,&mut r);}let dpi=self.dpi();r.top=76*dpi/96;r.bottom=r.top+panel_height(self.find_mode)*dpi/96;unsafe{InvalidateRect(self.hwnd,&r,0);}}
    }
    fn open_search(&mut self,mode:u8){
        if self.settings_open{self.show_settings(false);}
        self.find_mode=mode;let h=self.editors[self.s.active];
        if mode==3{let(line,_)=logical_position(&text(h),selection(h).0);set(self.goto,&line.to_string());}
        self.layout();let field=if mode==3{self.goto}else{self.find};unsafe{SetFocus(field);}send(field,EM_SETSEL,0,-1);
        self.panel_feedback(if mode==3{"Enter a document line number."}else{"Enter: next · Shift+Enter: previous"});
    }
    fn update_event(&mut self,event:update::Event)->bool{
        match event{
            update::Event::Available(release)=>{
                let installed=update::installed();
                let message=format!("New release: ZenPad {}\nInstalled version: {}\n\nWhat's new\n{}\n\n{}",release.tag,env!("CARGO_PKG_VERSION"),release.notes,if installed{"Update now downloads the installer, verifies SHA-256, and restarts ZenPad."}else{"Portable mode: open the official release page to download the new version."});
                let choice=popup(self.hwnd,NULL,Some(message),vec![(6,if installed{"Update now"}else{"Download"}.into()),(7,"Later".into())]).unwrap_or(7);
                if choice==6{if installed{update::download(release);}else{update::open_releases();}}
            },
            update::Event::Current=>{ask(self.hwnd,"ZenPad is up to date.",0x40);},
            update::Event::Failed(message)=>{error(self.hwnd,message);},
            update::Event::Ready(path)=>{
                if secondary_open(){update::discard(&path);error(self.hwnd,"Close other ZenPad windows before installing the update. Their recovery data will remain saved.");return false;}
                if !self.s.restore{update::discard(&path);error(self.hwnd,"Update cancelled. Enable previous-session restoration before updating, or download the release manually.");return false;}
                if !self.persist(true){update::discard(&path);error(self.hwnd,"Update cancelled because session recovery could not be saved.");return false;}
                match update::launch(&path){Ok(())=>return true,Err(e)=>{update::discard(&path);error(self.hwnd,e)}}
            }
        }false
    }
    fn go_to_line(&mut self){
        let h=self.editors[self.s.active];let source=text(h);let count=search::line_count(&source);
        if let Some(offset)=text(self.goto).trim().parse::<usize>().ok().and_then(|n|search::line_offset(&source,n)){
            self.find_mode=0;self.layout();unsafe{SetFocus(h);}select(h,offset,offset);
        }else{self.panel_feedback(&format!("Enter a line number from 1 to {count}."));unsafe{SetFocus(self.goto);}}
    }
    fn layout(&mut self) {
        if unsafe{IsIconic(self.hwnd)}!=0{return;}
        let mut r=Rect::default();
        unsafe{GetClientRect(self.hwnd,&mut r);}
        let (width,height)=(r.right,r.bottom);
        if width<=0||height<=0{return;}
        let dpi=self.dpi();
        let scale=|n:i32|n*dpi/96;
        let tab_h=scale(40);
        let bar_h=scale(36);
        let status_h=scale(30);
        let extra=scale(panel_height(self.find_mode));
        let caption=scale(46);
        let caption_start=width-3*caption;
        for (i,id) in [MINIMIZE,MAXIMIZE,WINDOW_CLOSE].into_iter().enumerate(){
            mv(self.button(id),caption_start+i as i32*caption,0,caption,tab_h);
        }
        if self.settings_open{self.settings_layout(width,height);return;}
        for &h in &self.settings_rows{show(h,false);}
        for &(id,h) in &self.buttons{if matches!(id,TAB_PREV|TAB_NEXT|NEW|H1|LIST|BOLD|ITALIC|STRIKE|LINK|TABLE|FINDPREV|FINDNEXT|GOTO_ACTION|REPLACEONE|REPLACEALL|HIDEFIND|MATCH_CASE|WHOLE_WORD){continue;}show(h,!matches!(id,SETTINGS_BACK|SETTINGS_UP|SETTINGS_DOWN|CLOSE)&&(!native_frame()||!matches!(id,MINIMIZE|MAXIMIZE|WINDOW_CLOSE)));}
        self.layout_tabs(width);
        let mut x=scale(3);
        for id in [FILEMENU,EDITMENU,VIEWMENU]{
            mv(self.button(id),x,tab_h,scale(54),bar_h);
            x+=scale(54);
        }
        mv(self.button(WRITING_MENU),x,tab_h,scale(108),bar_h);x+=scale(108);
        let start=(width/2-scale(146)).max(x+scale(5));
        for(i,id)in [H1,LIST,BOLD,ITALIC,STRIKE,LINK,TABLE].into_iter().enumerate(){
            let bx=start+i as i32*scale(40);
            let h=self.button(id);
            show(h,self.format_default&&bx+scale(40)<width-scale(44));
            mv(h,bx,tab_h+scale(2),scale(40),bar_h-scale(4));
        }
        mv(self.button(SETMENU),width-scale(43),tab_h+scale(2),scale(40),bar_h-scale(4));
        let fy=tab_h+bar_h;
        self.layout_search(width,fy);
        for(i,&h)in self.editors.iter().enumerate(){
            if i==self.s.active{mv(h,scale(12),fy+extra+scale(10),width-scale(38),height-fy-extra-status_h-scale(14)-if self.s.wrap{0}else{scale(14)});show(h,true);}else{show(h,false);}
        }
        let sy=height-status_h;
        let positions=[
            (scale(14),scale(112)),
            (scale(130),scale(155)),
            (scale(291),(width-scale(625)).max(scale(50))),
            (width-scale(322),scale(70))
        ];
        for (i,&h) in self.status.iter().enumerate(){
            show(h,false);
            mv(h,positions[i].0,sy+scale(7),positions[i].1,status_h-scale(7));
        }
        mv(self.button(EOL),width-scale(250),sy,scale(150),status_h);
        mv(self.button(ENC),width-scale(100),sy,scale(100),status_h);
        self.place_scrollbar();
        repaint_all(self.hwnd);
    }
    fn place_scrollbar(&self){
        if self.scrollbar.is_null(){return;}
        let Some(&edit)=self.editors.get(self.s.active)else{return};
        unsafe{
            let mut outer=Rect::default();let mut inner=Rect::default();
            GetWindowRect(edit,&mut outer);GetClientRect(edit,&mut inner);
            let mut origin=Point{x:outer.left,y:outer.top};
            ScreenToClient(self.hwnd,&mut origin);
            let gutter=(14*self.dpi()/96).max(8);
            if inner.bottom<=0{show(self.scrollbar,false);return;}
            // Dedicated gutter instead of covering a native scrollbar.
            mv(self.scrollbar,origin.x+outer.right-outer.left,origin.y,gutter,inner.bottom);
            show(self.scrollbar,true);
            let previous=SCROLL_VIEW.with(Cell::get);
            if previous.editor!=edit{
                if GetCapture()==self.scrollbar||GetCapture()==self.hscroll{ReleaseCapture();}
                SCROLL_DRAG.with(|v|v.set(None));
            }
            update_scroll(self.scrollbar,edit);
            mv(self.hscroll,origin.x,origin.y+outer.bottom-outer.top,outer.right-outer.left,gutter);
            show(self.hscroll,!self.s.wrap);
            if !self.s.wrap{update_horizontal(self.hscroll,edit);}
        }
    }
    fn sync_editor(&mut self,i:usize){
        let Some(&h)=self.editors.get(i)else{return;};
        let t=text(h);forget_edit(h);
        let old=&self.s.docs[i].text;
        if t!=*old&&t!=core::normalize(old,Ending::CrLf){
            if i==self.s.active{self.character_count=t.chars().count();self.line_index=None;}
            self.s.docs[i].text=t;
            HORIZ_MEASURE.with(|v|{if v.get().editor==h{v.set(HorizontalMeasure::default());}});
            self.s.docs[i].dirty=true;self.changed=true;self.update_tab(i);
        }
    }
    // Explicit commands still reconcile immediately. The idle timer only
    // reads editors with pending text changes, not on each keystroke.
    fn sync(&mut self){self.sync_editor(self.s.active);}
    fn flush_pending(&mut self){
        let pending=EDIT_PENDING.with(|v|std::mem::take(&mut *v.borrow_mut()));
        for h in pending{if let Some(i)=self.editors.iter().position(|&editor|editor==h){self.sync_editor(i);}}
    }
    fn update_tab(&self,i:usize){
        let Some(doc)=self.s.docs.get(i)else{return;};
        let changed=TAB_FRAME.with(|v|{let mut f=v.borrow_mut();if let Some(row)=f.rows.iter_mut().find(|r|r.index==i){let title=doc.title();if row.title!=title||row.dirty!=doc.dirty{row.title=title;row.dirty=doc.dirty;return true;}}false});
        if changed{unsafe{InvalidateRect(self.tab_strip,ptr::null(),0);}}
    }
    fn activate(&mut self,i:usize){if i>=self.s.docs.len(){return;}self.flush_pending();cancel_tab_animation(self.tab_strip);self.s.active=i;self.line_index=None;self.character_count=self.s.docs[i].text.chars().count();self.changed=true;self.reveal_active_tab();self.layout();if !self.settings_open{unsafe{SetFocus(self.editors[i]);}}self.status();}
    fn status(&mut self){
        let i=self.s.active; let Some(&h)=self.editors.get(i)else{return;}; if pending_edit(h)||unsafe{IsIconic(self.hwnd)}!=0{return;}let Some(d)=self.s.docs.get(i)else{return;}; let(mut a,mut b)=(0u32,0u32);send(h,EM_GETSEL,&mut a as *mut _ as W,&mut b as *mut _ as L);
        let index=self.line_index.get_or_insert_with(||text_offsets::LineIndex::new(&d.text));let (line,col)=index.position(a as usize);let label=format!("Ln {}, Col {}",line,col);
        let values=[label,format!("{} characters",self.character_count),if d.markdown{"Markdown source".into()}else{"Plain text".into()},format!("{}%",self.s.font_size as u32*100/12)];
        let changed=STATUS_VALUES.with(|v|{let mut old=v.borrow_mut();if *old==values{false}else{*old=values;true}});
        if changed{unsafe{let mut r=Rect::default();GetClientRect(self.hwnd,&mut r);r.top=r.bottom-30*self.dpi()/96;InvalidateRect(self.hwnd,&r,0);}}
        set_if_changed(self.button(EOL),d.ending.label());
        set_if_changed(self.button(ENC),d.encoding.label());
        set_if_changed(self.hwnd,&format!("{}{} — ZenPad",d.title(),if d.dirty{" •"}else{""}));
        if !self.settings_open&&!self.scrollbar.is_null(){update_scroll(self.scrollbar,h);if !self.s.wrap{update_horizontal(self.hscroll,h);}}
    }
    fn append(&mut self,d:Document,baseline:Option<u64>){if self.s.docs.len()>=MAX_TABS{error(self.hwnd,"Maximum 64 tabs");return;}self.sync();let i=self.s.docs.len();let Some(editor)=self.make_editor(&d)else{error(self.hwnd,"Windows could not load the document into an editor control.");return;};self.s.docs.push(d);self.baseline.push(baseline);self.editors.push(editor);self.activate(i);begin_tab_animation(self.tab_strip,i,tab_animations_enabled());}
    fn open(&mut self,path:PathBuf){if let Some(i)=self.s.docs.iter().position(|d|d.path.as_ref()==Some(&path)){self.sync();self.activate(i);self.remember(&path);return;}match Document::open(path.clone()){Ok(d)=>{let base=core::read_limited(&path,MAX_FILE).ok().filter(|b|core::decode(b).is_ok_and(|(t,_)|t==d.text)).map(|b|hash(&b));let count=self.s.docs.len();self.append(d,base);if self.s.docs.len()>count{self.remember(&path);}},Err(e)=>error(self.hwnd,e)}}
    fn save(&mut self,as_new:bool)->bool{self.sync();let i=self.s.active;let old=self.s.docs[i].path.clone();let path=if as_new||old.is_none(){let Some(p)=dialog(self.hwnd,true,old.as_deref())else{return false};p}else{old.clone().unwrap()};if path.exists()&&old.as_ref()==Some(&path){let now=core::read_limited(&path,MAX_FILE).ok().map(|b|hash(&b));if self.baseline[i].is_none()||now!=self.baseline[i]{if ask(self.hwnd,"File may have changed outside ZenPad. Overwrite it?",0x34)!=6{return false;}}}if self.s.docs[i].ending==Ending::Mixed{error(self.hwnd,"Mixed line endings: choose a line ending in the status bar before saving.");return false;}match self.s.docs[i].save(path){Ok(())=>{self.baseline[i]=self.s.docs[i].path.as_ref().and_then(|p|core::read_limited(p,MAX_FILE).ok()).map(|b|hash(&b));if let Some(path)=self.s.docs[i].path.clone(){self.remember(&path);}self.update_tab(i);self.changed=true;self.persist(false);self.status();true},Err(e)=>{error(self.hwnd,e);false}}}
    fn close_tab(&mut self){cancel_tab_drag(self.tab_strip);self.sync();let i=self.s.active;if self.s.docs[i].dirty{match ask(self.hwnd,"Save changes before closing this tab?",0x33){6=>{if !self.save(false){return;}},7=>{},_=>return}}unsafe{SetFocus(self.hwnd);if GetCapture()==self.scrollbar||GetCapture()==self.hscroll{ReleaseCapture();}}SCROLL_DRAG.with(|v|v.set(None));SCROLL_VIEW.with(|v|v.set(ScrollView{editor:NULL,model:ScrollModel::default()}));let old=self.editors.remove(i);unsafe{DestroyWindow(old);}self.s.docs.remove(i);self.baseline.remove(i);if self.s.docs.is_empty(){self.s.docs.push(Document::default());self.baseline.push(None);self.add_editor(0);}self.s.active=i.min(self.s.docs.len()-1);self.rebuild_tabs();self.activate(self.s.active);self.persist(false);}
    fn persist(&mut self,closing:bool)->bool{self.flush_pending();if closing{self.sync();}if !self.changed&&!closing{return true;}let Some(p)=session_path()else{return false};let rotate=closing||self.last_backup.is_none_or(|t|t.elapsed()>=std::time::Duration::from_secs(60));match recovery::checkpoint(&p,&self.s,rotate){Ok(())=>{self.changed=false;if rotate{self.last_backup=Some(std::time::Instant::now());}true},Err(e)=>{if closing{error(self.hwnd,format!("Session recovery failed: {e}"));}false}}}
    fn quit(&mut self)->bool{self.sync();if !self.s.restore{for i in 0..self.s.docs.len(){self.activate(i);if self.s.docs[i].dirty{match ask(self.hwnd,"Save changes before exiting?",0x33){6=>{if !self.save(false){return false;}},7=>{},_=>return false}}}}if !self.persist(true)&&ask(self.hwnd,"Recovery could not be saved. Exit anyway?",0x34)!=6{return false;}true}
    fn toggle_wrap(&mut self){
        self.sync();self.s.wrap=!self.s.wrap;
        for &h in &self.editors{
            let first=send(h,EM_GETFIRSTVISIBLELINE,0,0).max(0)as usize;
            let anchor=send(h,EM_LINEINDEX,first,0).max(0);
            rich_wrap(h,self.s.wrap);
            let line=send(h,EM_LINEFROMCHAR,anchor as W,0).max(0);
            let first=send(h,EM_GETFIRSTVISIBLELINE,0,0).max(0);
            send(h,EM_LINESCROLL,0,line-first);
            if self.s.wrap{let mut p=rich_position(h);p.x=0;rich_scroll(h,p);}
        }
        self.changed=true;self.layout();self.status();
    }
    fn search(&mut self,kind:u16){
        let h=self.editors[self.s.active];let query=text(self.find);
        if query.is_empty(){self.panel_feedback("Enter text to find.");return;}
        let source=text(h);let replacement=text(self.replacement);let options=search_options();
        if kind==REPLACEALL{
            let Some((result,count))=search::replace_all_with(&source,&query,&replacement,MAX_FILE,options)else{self.panel_feedback("Replacement would exceed the document size limit.");return;};
            if count>0&&result!=source{select(h,0,source.encode_utf16().count());replace_selection(h,&result);self.sync();}
            self.panel_feedback(&format!("{count} occurrence(s) replaced."));return;
        }
        let(a,b)=selection(h);
        if kind==REPLACEONE&&search::selected_match(&source,&query,(a,b),options){
            if source.len().saturating_sub(utf16_slice(&source,a,b).len()).saturating_add(replacement.len())>MAX_FILE{self.panel_feedback("Replacement would exceed the document size limit.");return;}
            replace_selection(h,&replacement);self.sync();
        }
        if let Some(m)=search::find_with(&text(h),&query,selection(h),kind==FINDPREV,options){
            select(h,m.start,m.end);self.panel_feedback(&format!("Match {} of {}",m.number,m.total));
        }else{self.panel_feedback("No matches found.");}
    }
    fn format(&mut self,id:u16){let h=self.editors[self.s.active];let(a,b)=selection(h);let t=utf16_slice(&text(h),a,b);let v=match id{H1=>format!("# {t}"),LIST=>format!("- {t}"),BOLD=>core::wrap_markup(&t,"**","**"),ITALIC=>core::wrap_markup(&t,"*","*"),STRIKE=>core::wrap_markup(&t,"~~","~~"),LINK=>format!("[{}](https://)",if t.is_empty(){"text"}else{&t}),TABLE=>"| Column 1 | Column 2 |\r\n| --- | --- |\r\n|  |  |".into(),_=>return};replace_selection(h,&v);self.s.docs[self.s.active].markdown=true;self.refresh_proofing();self.sync();unsafe{SetFocus(h);}}
    fn refresh_proofing(&self){
        let enabled=pref("spell-check",1,1)!=0;
        for (i,&h) in self.editors.iter().enumerate(){rich_proofing(h,enabled&&!self.s.docs[i].markdown);}
    }
    fn toggle_proofing(&self,key:&str,default:u8){
        if let Err(e)=write_pref(key,1-pref(key,default,1)){error(self.hwnd,e);}
    }
    fn editor_context(&mut self,h:H,point:L){
        if self.settings_open||self.editors.get(self.s.active).copied()!=Some(h){return;}
        let source=text(h);
        let mut p=Point{x:(point as u16 as i16)as i32,y:((point>>16)as u16 as i16)as i32};
        let mut selected=selection(h);
        let units=rich_units(h);
        if point==-1{
            let caret=text_offsets::to_native(&units,selected.0);
            p=Point::default();
            send(h,0x00d6,&mut p as *mut _ as W,caret as L);
            let mut rect=Rect::default();unsafe{GetClientRect(h,&mut rect);}
            p.x=p.x.clamp(0,(rect.right-1).max(0));p.y=(p.y+18*self.dpi()/96).clamp(0,(rect.bottom-1).max(0));
            unsafe{ClientToScreen(h,&mut p);}
        }else{
            let mut client=p;unsafe{ScreenToClient(h,&mut client);}
            let index=send(h,0x00d7,0,&client as *const _ as L);
            if index>=0{
                let offset=text_offsets::to_document(&units,index as usize);
                if selected.0==selected.1||offset<selected.0||offset>=selected.1{
                    set_selection(h,offset,offset);selected=(offset,offset);
                }
            }
        }
        unsafe{SetFocus(h);}
        let mut suggestions=Vec::new();
        let mut spell_range=None;
        if pref("spell-check",1,1)!=0&&!self.s.docs[self.s.active].markdown{
            if let Some((a,b,word))=writing::word_at(&source,selected){
                if let Ok(checker)=spelling::Checker::open(pref("spelling-language",0,2)){
                    if let Ok(Some(miss))=checker.first(&word){
                        if miss.start==0&&miss.end==word.encode_utf16().count(){
                            if miss.action==2&&!miss.replacement.is_empty(){suggestions.push(miss.replacement);}
                            if miss.action==3{suggestions.push(String::new());}
                            for candidate in checker.suggestions(&word).unwrap_or_default(){
                                if candidate!=word&&!suggestions.contains(&candidate){suggestions.push(candidate);}
                            }
                            suggestions.retain(|v|v!=&word&&v.chars().count()<=100&&!v.chars().any(char::is_control));
                            suggestions.truncate(3);spell_range=Some((a,b));
                        }
                    }
                }
            }
        }
        let mut items:Vec<(i32,String)>=suggestions.iter().enumerate().map(|(i,value)|((10000+i)as i32,if value.is_empty(){"Delete misspelling".into()}else{format!("Replace with: {value}")})).collect();
        let has_selection=selected.0!=selected.1;
        let can_undo=send(h,EM_CANUNDO,0,0)!=0;
        let can_redo=send(h,0x0455,0,0)!=0;
        let can_paste=send(h,0x0432,13,0)!=0;
        for (id,label,enabled) in [
            (UNDO,"Undo\tCtrl+Z",can_undo),(REDO,"Redo\tCtrl+Y",can_redo),
            (CUT,"Cut\tCtrl+X",has_selection),(COPY,"Copy\tCtrl+C",has_selection),
            (PASTE,"Paste\tCtrl+V",can_paste),(DELETE_SELECTION,"Delete\tDel",has_selection),
            (SELECTALL,"Select all\tCtrl+A",!source.is_empty()),(SPELL,"Check spelling\tF7",pref("spell-check",1,1)!=0&&!source.is_empty())
        ]{items.push((if enabled{id as i32}else{0},label.into()));}
        let choice=popup_at(self.hwnd,NULL,None,items,Some(p)).unwrap_or(0);
        if choice==0||self.editors.get(self.s.active).copied()!=Some(h){return;}
        if choice>=10000{
            if let (Some(value),Some((a,b)))=(suggestions.get((choice-10000)as usize),spell_range){
                if text(h)==source&&source.len().saturating_sub(utf16_slice(&source,a,b).len()).saturating_add(value.len())<=MAX_FILE{
                    set_selection(h,a,b);replace_selection(h,value);self.sync();self.status();
                }
            }
        }else{self.command(choice as u16);}
        unsafe{SetFocus(h);}
    }
    fn check_spelling(&mut self){
        if pref("spell-check",1,1)==0{ask(self.hwnd,"Spell check is off. Enable it in Settings.",0x40);return;}
        if self.settings_open{self.show_settings(false);}
        let h=self.editors[self.s.active];let source=text(h);
        let Some((base,scope))=writing::check_scope(&source,selection(h))else{ask(self.hwnd,"Place the cursor before text or select up to 8,192 characters to check.",0x40);return;};
        let checker=match spelling::Checker::open(pref("spelling-language",0,2)){Ok(c)=>c,Err(e)=>{error(self.hwnd,e);return;}};
        let miss=match checker.first(&scope){Ok(Some(e))=>e,Ok(None)=>{ask(self.hwnd,"No spelling issues found in the checked text.",0x40);return;},Err(e)=>{error(self.hwnd,e);return;}};
        let (a,b)=(base+miss.start,base+miss.end);
        let word=utf16_slice(&source,a,b);select(h,a,b);unsafe{SetFocus(h);}
        let mut suggestions=if miss.action==2&&!miss.replacement.is_empty(){vec![miss.replacement]}else{checker.suggestions(&word).unwrap_or_default()};
        suggestions.retain(|s|s!=&word&&!s.is_empty()&&!s.chars().any(char::is_control)&&s.chars().count()<=100);
        if miss.action==3{suggestions.insert(0,String::new());}
        if suggestions.is_empty(){ask(self.hwnd,"Possible spelling issue selected. No replacement suggestions are available.",0x40);return;}
        let mut items:Vec<(i32,String)>=suggestions.iter().enumerate().map(|(i,value)|((i+1)as i32,if value.is_empty(){"Delete selected text".into()}else{format!("Replace with: {value}")})).collect();
        items.push((99,"Keep original".into()));
        let choice=themed_menu(self.hwnd,self.button(WRITING_MENU),items).unwrap_or(0);
        if choice==99&&text(h)==source&&selection(h)==(a,b){select(h,b,b);}
        if choice>0&&choice!=99{if let Some(value)=suggestions.get(choice as usize-1){
            if self.editors.get(self.s.active).copied()==Some(h)&&text(h)==source&&selection(h)==(a,b){
                if source.len().saturating_sub(word.len()).saturating_add(value.len())<=MAX_FILE{replace_selection(h,value);self.sync();}
            }
        }}
        unsafe{SetFocus(h);}
    }
    fn autocorrect_space(&mut self,h:H)->bool{
        if self.settings_open||self.s.docs[self.s.active].markdown||self.editors.get(self.s.active).copied()!=Some(h)||pref("autocorrect",0,1)==0||pref("spell-check",1,1)==0{return false;}
        // Avoid reading/rewriting a large file on every keystroke. No changes
        // on paste, selected text, non-word tokens, or unverified suggestions.
        if unsafe{GetWindowTextLengthW(h)}>65536{return false;}
        let (a,b)=selection(h);if a!=b{return false;}
        let source=text(h);
        let Some((start,word))=writing::word_before_space(&source,a)else{return false;};
        let Some(replacement)=spelling::auto_replacement(&word,pref("spelling-language",0,2))else{return false;};
        if text(h)!=source||selection(h)!=(a,b){return false;}
        set_selection(h,start,a);replace_selection(h,&format!("{replacement} "));self.sync();self.status();true
    }
    fn writing_tool(&mut self,id:u16){
        let h=self.editors[self.s.active];let source=text(h);let(a,b)=selection(h);
        let selected=if a==b{source.clone()}else{utf16_slice(&source,a,b)};
        if id==WRITE_STATS{let(words,chars,lines)=writing::statistics(&selected);ask(self.hwnd,&format!("{}\n\nWords: {words}\nCharacters: {chars}\nLines: {lines}",if a==b{"Document statistics"}else{"Selection statistics"}),0x40);return;}
        if a==b&&ask(self.hwnd,"Apply this writing tool to the entire document?",0x34)!=6{return;}
        let replacement=writing::transform(&selected,(id-WRITE_UPPER)as u8);
        if replacement==selected{return;}
        if source.len().saturating_sub(selected.len()).saturating_add(replacement.len())>MAX_FILE{error(self.hwnd,"Result exceeds the document size limit.");return;}
        if a==b{select(h,0,source.encode_utf16().count());}else{select(h,a,b);}
        replace_selection(h,&replacement);self.sync();unsafe{SetFocus(h);}
    }
    fn menu(&self,id:u16)->u16{let entries:&[(u16,&str)]=match id{FILEMENU=>&[(NEW,"New tab\tCtrl+N"),(NEW_WINDOW,"New window\tCtrl+Shift+N"),(MOVE_WINDOW,"Move tab to new window"),(OPEN_WORKSPACE,"Open saved window…"),(NEW_MD,"New Markdown tab"),(OPEN,"Open…\tCtrl+O"),(RECENT_MENU,"Recent files…"),(SAVE,"Save\tCtrl+S"),(SAVEAS,"Save as…\tCtrl+Shift+S"),(SAVE_ALL,"Save all\tCtrl+Alt+S"),(PAGE_SETUP,"Page setup…"),(PRINT_PREVIEW,"Print preview…"),(PRINT,"Print…\tCtrl+P"),(IMPORT,"Import from Windows Notepad…"),(CLOSE,"Close tab\tCtrl+W"),(EXIT,"Exit")],EDITMENU=>&[(UNDO,"Undo\tCtrl+Z"),(REDO,"Redo\tCtrl+Y"),(CUT,"Cut\tCtrl+X"),(COPY,"Copy\tCtrl+C"),(PASTE,"Paste\tCtrl+V"),(SELECTALL,"Select all\tCtrl+A"),(FIND,"Find\tCtrl+F"),(REPLACE,"Replace\tCtrl+H"),(GOTO,"Go to line\tCtrl+G"),(SPELL,"Check spelling\tF7")],WRITING_MENU=>&[(SPELL,"Check spelling\tF7"),(AUTO_TOGGLE,"Autocorrect while typing"),(WRITE_STATS,"Word count"),(WRITE_UPPER,"UPPERCASE selection"),(WRITE_LOWER,"lowercase selection"),(WRITE_SENTENCE,"Sentence capitalization"),(WRITE_TRIM,"Trim trailing spaces")],VIEWMENU|SETMENU=>&[(WRAP,"Toggle word wrap"),(DARK,"Toggle light/dark"),(GLASS,"Glass appearance"),(FONTPLUS,"Zoom in\tCtrl++"),(FONTMINUS,"Zoom out\tCtrl+-"),(CHOOSE_FONT,"Choose font…"),(MONO,"Toggle monospace font"),(RESTORE,"Toggle session restoration"),(FORMAT,"Toggle Markdown source mode"),(MARKDOWN_PREVIEW,"Markdown preview…"),(LEFT,"Move tab left"),(RIGHT,"Move tab right"),(CHECK_UPDATE,"Check for updates…")],ENC=>&[(E_UTF8,"UTF-8"),(E_BOM,"UTF-8 with BOM"),(E_LE,"UTF-16 LE"),(E_BE,"UTF-16 BE"),(E_ANSI,"Windows-1252")],EOL=>&[(L_CRLF,"Windows (CRLF)"),(L_LF,"Unix (LF)"),(L_CR,"Mac (CR)")],_=>&[]};let items=entries.iter().map(|&(id,label)|{
        let checked=match id{WRAP=>self.s.wrap,DARK=>self.s.dark,GLASS=>self.glass,MONO=>self.s.mono,RESTORE=>self.s.restore,FORMAT=>self.s.docs[self.s.active].markdown,AUTO_TOGGLE=>pref("autocorrect",0,1)!=0,_=>false};
        (id as i32,if checked{format!("✓  {label}")}else{label.to_owned()})
    }).collect();
    themed_menu(self.hwnd,self.button(id),items).unwrap_or(0) as u16
    }
    fn command(&mut self,mut id:u16)->bool{if id==SETMENU{self.show_settings(true);return false;}if matches!(id,FILEMENU|EDITMENU|VIEWMENU|WRITING_MENU|ENC|EOL){id=self.menu(id);}let i=self.s.active;let h=self.editors[i];match id{MINIMIZE=>{unsafe{ShowWindow(self.hwnd,6);}},MAXIMIZE=>{unsafe{ShowWindow(self.hwnd,if IsZoomed(self.hwnd)!=0{9}else{3});}queue_layout(self.hwnd);},WINDOW_CLOSE=>{unsafe{PostMessageW(self.hwnd,WM_CLOSE,0,0);}},SETTINGS_BACK=>self.show_settings(false),SETTINGS_UP=>{self.settings_offset=self.settings_offset.saturating_sub(1);self.layout();},SETTINGS_DOWN=>{self.settings_offset=self.settings_offset.saturating_add(1);self.layout();},CHECK_UPDATE=>request_update(true),NEW_WINDOW=>self.new_workspace(false),MOVE_WINDOW=>self.new_workspace(true),OPEN_WORKSPACE=>self.open_workspace(),RECENT_MENU=>self.open_recent(),CHOOSE_FONT=>self.choose_font(),PRINT=>self.print_document(),PAGE_SETUP=>self.page_setup(),PRINT_PREVIEW=>self.print_preview(),MARKDOWN_PREVIEW=>self.markdown_preview(),SPELL=>self.check_spelling(),AUTO_TOGGLE=>self.toggle_proofing("autocorrect",0),WRITE_UPPER..=WRITE_STATS=>self.writing_tool(id),IMPORT=>self.import_notepad(false),AUTO_IMPORT=>self.import_notepad(true),NEW=>self.append(Document::default(),None),NEW_MD=>self.append(Document{markdown:true,..Document::default()},None),SAVE_ALL=>{self.sync();let old=self.s.active;for j in 0..self.s.docs.len(){if self.s.docs[j].dirty{self.activate(j);if !self.save(false){break;}}}self.activate(old);},OPEN=>{if let Some(p)=dialog(self.hwnd,false,None){self.open(p);}},SAVE=>{self.save(false);},SAVEAS=>{self.save(true);},CLOSE=>self.close_tab(),EXIT=>return self.quit(),UNDO=>{send(h,EM_UNDO,0,0);self.sync();},REDO=>{send(h,0x0454,0,0);self.sync();},CUT|COPY|PASTE=>{send(h,match id{CUT=>0x300,COPY=>0x301,_=>0x302},0,0);self.sync();},SELECTALL=>select(h,0,usize::MAX),DELETE_SELECTION=>{let(a,b)=selection(h);if a!=b{replace_selection(h,"");self.sync();}},FIND|REPLACE|GOTO=>self.open_search(match id{FIND=>1,REPLACE=>2,_=>3}),GOTO_ACTION=>self.go_to_line(),MATCH_CASE|WHOLE_WORD=>{let(key,default)=if id==MATCH_CASE{("match-case",1)}else{("whole-word",0)};self.toggle_proofing(key,default);unsafe{InvalidateRect(self.button(id),ptr::null(),0);}self.panel_feedback("Search options updated.");},FINDPREV|FINDNEXT|REPLACEONE|REPLACEALL=>{if self.find_mode==0||self.find_mode==3{self.open_search(1);}self.search(id);},HIDEFIND=>{self.find_mode=0;self.layout();unsafe{SetFocus(h);}},WRAP=>self.toggle_wrap(),DARK=>self.change_theme(if self.s.dark{1}else{2}),GLASS=>{let enabled=!self.glass;match save_glass_preference(enabled){Ok(())=>{self.glass=enabled;self.fonts();},Err(e)=>error(self.hwnd,e)}},FONTPLUS|FONTMINUS=>{self.s.font_size=(self.s.font_size as i32+if id==FONTPLUS{1}else{-1}).clamp(8,36)as u16;self.fonts();},MONO=>self.toggle_mono(),RESTORE=>self.s.restore=!self.s.restore,FORMAT=>{self.s.docs[i].markdown=!self.s.docs[i].markdown;self.refresh_proofing();},TAB_PREV=>self.scroll_tabs(-1),TAB_NEXT=>self.scroll_tabs(1),PREV|NEXT=>{self.sync();let n=if id==PREV{(i+self.s.docs.len()-1)%self.s.docs.len()}else{(i+1)%self.s.docs.len()};self.activate(n);},LEFT|RIGHT=>{self.sync();let n=if id==LEFT{i.saturating_sub(1)}else{(i+1).min(self.s.docs.len()-1)};self.reorder_tab(h,if n>i{n+1}else{n});},H1|LIST|BOLD|ITALIC|STRIKE|LINK|TABLE=>self.format(id),E_UTF8..=E_ANSI=>{self.s.docs[i].encoding=[Encoding::Utf8,Encoding::Utf8Bom,Encoding::Utf16Le,Encoding::Utf16Be,Encoding::Windows1252][(id-E_UTF8)as usize];self.s.docs[i].dirty=true;self.update_tab(i);},L_CRLF..=L_CR=>{self.s.docs[i].ending=[Ending::CrLf,Ending::Lf,Ending::Cr][(id-L_CRLF)as usize];self.s.docs[i].dirty=true;self.update_tab(i);},_ if id>=ID_SETTING&&((id-ID_SETTING)as usize)<SETTINGS.len()=>self.setting((id-ID_SETTING)as usize),_ if id>=ID_TAB_CLOSE&&((id-ID_TAB_CLOSE)as usize)<self.s.docs.len()=>{self.sync();self.activate((id-ID_TAB_CLOSE)as usize);self.close_tab();},_ if id>=ID_TAB&&((id-ID_TAB)as usize)<self.s.docs.len()=>{self.sync();self.activate((id-ID_TAB)as usize);},_=>return false}self.changed=true;self.status();false}
    fn draw_tab_close(&self,d:&DrawItem,i:usize){
        let Some(doc)=self.s.docs.get(i)else{return;};
        let active=i==self.s.active;let pressed=d.item_state&1!=0;
        let bg=if active{self.bar_bg()}else{self.top_bg()};
        paint(d.dc,d.rect,bg);
        let cx=(d.rect.left+d.rect.right)/2;let cy=(d.rect.top+d.rect.bottom)/2;
        let sc=|n:i32|n*self.dpi()/96;
        if doc.dirty&&!pressed{circle(d.dc,cx,cy,sc(3),self.muted());}
        else{if pressed{rounded(d.dc,d.rect,self.divider(),sc(7));}let r=sc(4);stroke(d.dc,cx-r,cy-r,cx+r+1,cy+r+1,self.fg());stroke(d.dc,cx-r,cy+r,cx+r+1,cy-r-1,self.fg());}
    }
    fn draw_setting(&self,d:&DrawItem,i:usize){
        let Some(&(label,description))=SETTINGS.get(i)else{return;};
        let sc=|n:i32|n*self.dpi()/96;
        paint(d.dc,d.rect,palette().bg());
        rounded(d.dc,d.rect,if d.item_state&1!=0{self.divider()}else if self.s.dark{color(42,47,57)}else{color(237,242,249)},sc(12));
        let right=d.rect.right-sc(175);
        let title=Rect{left:d.rect.left+sc(18),top:d.rect.top+sc(7),right,bottom:d.rect.top+sc(32)};
        let desc=Rect{left:title.left,top:d.rect.top+sc(31),right,bottom:d.rect.bottom-sc(5)};
        draw_label(d.dc,self.ui_font,label,title,self.fg(),false);
        draw_label(d.dc,self.ui_font,description,desc,self.muted(),false);
        let value=Rect{left:right+sc(6),top:d.rect.top+sc(12),right:d.rect.right-sc(12),bottom:d.rect.bottom-sc(12)};
        rounded(d.dc,value,self.bar_bg(),sc(7));
        draw_label(d.dc,self.ui_font,&self.setting_value(i),value,self.fg(),true);
        if d.item_state&0x10!=0{paint(d.dc,Rect{left:title.left,right:value.right,top:d.rect.bottom-2,bottom:d.rect.bottom-1},self.muted());}
    }
    fn draw(&self,d:&DrawItem) {
        let id=d.ctl_id as u16;
        if id>=ID_SETTING{self.draw_setting(d,(id-ID_SETTING)as usize);return;}
        if id>=ID_TAB_CLOSE{self.draw_tab_close(d,(id-ID_TAB_CLOSE)as usize);return;}
        let tab=id>=ID_TAB;
        let index=id.saturating_sub(ID_TAB) as usize;
        let active=tab&&index==self.s.active;
        let pressed=d.item_state&1!=0;
        let top=tab||matches!(id,TAB_PREV|TAB_NEXT|NEW|CLOSE|MINIMIZE|MAXIMIZE|WINDOW_CLOSE|SETTINGS_BACK);
        let base=if top{self.top_bg()}else{self.bar_bg()};
        paint(d.dc,d.rect,base);
        let selected=if self.s.dark{color(50,60,77)}else{color(212,227,244)};
        let scale=|n:i32|n*self.dpi()/96;
        if matches!(id,FINDPREV|FINDNEXT|GOTO_ACTION|REPLACEONE|REPLACEALL|HIDEFIND|MATCH_CASE|WHOLE_WORD){
            let p=palette();let toggled=(id==MATCH_CASE&&pref("match-case",1,1)!=0)||(id==WHOLE_WORD&&pref("whole-word",0,1)!=0);let primary=matches!(id,FINDNEXT|GOTO_ACTION)||toggled;let r=Rect{left:d.rect.left+1,top:d.rect.top+1,right:d.rect.right-1,bottom:d.rect.bottom-1};
            rounded(d.dc,r,if pressed{selected}else if primary{if p.dark{color(47,82,121)}else{color(197,223,251)}}else{p.divider()},scale(8));
            if !primary&&!pressed{rounded(d.dc,Rect{left:r.left+1,top:r.top+1,right:r.right-1,bottom:r.bottom-1},p.bg(),scale(7));}
            let label=text(d.hwnd);let label=if toggled{format!("✓ {label}")}else{label};draw_label(d.dc,self.ui_font,&label,r,p.fg(),true);
            if d.item_state&0x10!=0{paint(d.dc,Rect{left:r.left+scale(8),right:r.right-scale(8),top:r.bottom-2,bottom:r.bottom-1},p.muted());}return;
        }
        if tab {
            if active{
                rounded(d.dc,d.rect,self.divider(),scale(13));
                rounded(d.dc,Rect{left:d.rect.left+1,top:d.rect.top+1,right:d.rect.right-1,bottom:d.rect.bottom},self.bar_bg(),scale(12));
                paint(d.dc,Rect{top:d.rect.bottom-scale(8),..d.rect},self.bar_bg());
            } else if pressed {
                rounded(d.dc,d.rect,selected,scale(10));
            } else {
                let x=d.rect.right-1;
                paint(d.dc,Rect{left:x,right:x+1,top:d.rect.top+scale(9),bottom:d.rect.bottom-scale(8)},self.divider());
            }
            if let Some(doc)=self.s.docs.get(index){
                let mut r=d.rect;r.left+=scale(13);r.right-=scale(29);
                draw_label(d.dc,self.ui_font,&doc.title(),r,if active{self.fg()}else{self.muted()},false);
                // The in-tab close control owns the dirty indicator.
            }
            return;
        }
        if pressed{
            if id==WINDOW_CLOSE{paint(d.dc,d.rect,color(175,32,42));}
            else{rounded(d.dc,Rect{left:d.rect.left+2,top:d.rect.top+2,right:d.rect.right-2,bottom:d.rect.bottom-2},selected,scale(7));}
        }
        let cx=(d.rect.left+d.rect.right)/2;
        let cy=(d.rect.top+d.rect.bottom)/2;
        let ink=self.fg();
        let x=scale(6);
        let line=|a:i32,b:i32,c:i32,e:i32|stroke(d.dc,cx+a,cy+b,cx+c,cy+e,ink);
        match id {
            MINIMIZE=>line(-x,0,x,0),
            MAXIMIZE=>{
                if unsafe{IsZoomed(self.hwnd)}!=0{
                    line(-x+2,-x,x,-x);line(x,-x,x,x-2);
                    line(-x,-x+2,x-2,-x+2);line(x-2,-x+2,x-2,x);line(x-2,x,-x,x);line(-x,x,-x,-x+2);
                }else{line(-x,-x,x,-x);line(x,-x,x,x);line(x,x,-x,x);line(-x,x,-x,-x);}
            },
            WINDOW_CLOSE|CLOSE|HIDEFIND=>{line(-x,-x,x,x);line(-x,x,x,-x);},
            NEW=>{line(-x,0,x,0);line(0,-x,0,x);},
            TAB_PREV=>{line(2,-x,-3,0);line(-3,0,2,x);},
            TAB_NEXT=>{line(-2,-x,3,0);line(3,0,-2,x);},
            LIST=>{for dy in [-5,0,5]{circle(d.dc,cx-7,cy+dy,1,ink);line(-3,dy,7,dy);}},
            TABLE=>{line(-x,-x,x,-x);line(x,-x,x,x);line(x,x,-x,x);line(-x,x,-x,-x);line(0,-x,0,x);line(-x,0,x,0);},
            STRIKE=>{draw_label(d.dc,self.ui_font,"S",d.rect,ink,true);line(-x,0,x,0);},
            SETTINGS_UP=>{line(-x,2,0,-3);line(0,-3,x,2);},
            SETTINGS_DOWN=>{line(-x,-2,0,3);line(0,3,x,-2);},
            SETTINGS_BACK=>draw_label(d.dc,self.ui_font,"←  Back",d.rect,ink,true),
            SETMENU=>draw_label(d.dc,self.ui_font,"⚙",d.rect,ink,true),
            LINK=>draw_label(d.dc,self.ui_font,"∞",d.rect,ink,true),
            ITALIC=>draw_label(d.dc,self.ui_font,"𝑰",d.rect,ink,true),
            _=>draw_label(d.dc,self.ui_font,&text(d.hwnd),d.rect,ink,true)
        }
        if d.item_state&0x10!=0 {
            // Keyboard focus remains visible without the stock button border.
            paint(d.dc,Rect{left:d.rect.left+scale(8),right:d.rect.right-scale(8),top:d.rect.bottom-2,bottom:d.rect.bottom-1},self.muted());
        }
    }
}
// Paint a bounded invalid rectangle offscreen, then present it in one blit.
fn buffered(dc:H,r:Rect,draw:impl FnOnce(H)){
    let width=r.right-r.left;let height=r.bottom-r.top;
    if width<=0||height<=0{return;}
    if i64::from(width)*i64::from(height)>16_777_216{draw(dc);return;}
    unsafe{
        let mem=CreateCompatibleDC(dc);
        if mem.is_null(){draw(dc);return;}
        let bitmap=CreateCompatibleBitmap(dc,width,height);
        if bitmap.is_null(){DeleteDC(mem);draw(dc);return;}
        let old=SelectObject(mem,bitmap);
        if old.is_null()||old as isize == -1{DeleteObject(bitmap);DeleteDC(mem);draw(dc);return;}
        SetViewportOrgEx(mem,-r.left,-r.top,ptr::null_mut());
        draw(mem);
        BitBlt(dc,r.left,r.top,width,height,mem,r.left,r.top,0x00cc0020);
        SelectObject(mem,old);DeleteObject(bitmap);DeleteDC(mem);
    }
}
fn paint(dc:H,r:Rect,c:u32){
    if r.right<=r.left||r.bottom<=r.top{return;}
    unsafe{let b=CreateSolidBrush(c);FillRect(dc,&r,b);DeleteObject(b);}
}
fn rounded(dc:H,r:Rect,c:u32,radius:i32){
    unsafe{
        let b=CreateSolidBrush(c);let old=SelectObject(dc,b);let pen=SelectObject(dc,GetStockObject(8));
        RoundRect(dc,r.left,r.top,r.right,r.bottom,radius,radius);
        SelectObject(dc,pen);SelectObject(dc,old);DeleteObject(b);
    }
}
fn circle(dc:H,x:i32,y:i32,r:i32,c:u32){
    unsafe{
        let b=CreateSolidBrush(c);let old=SelectObject(dc,b);let pen=SelectObject(dc,GetStockObject(8));
        Ellipse(dc,x-r,y-r,x+r+1,y+r+1);SelectObject(dc,pen);SelectObject(dc,old);DeleteObject(b);
    }
}
fn stroke(dc:H,x:i32,y:i32,ex:i32,ey:i32,c:u32){
    unsafe{let p=CreatePen(0,1,c);let old=SelectObject(dc,p);MoveToEx(dc,x,y,ptr::null_mut());LineTo(dc,ex,ey);SelectObject(dc,old);DeleteObject(p);}
}
fn draw_label(dc:H,font:H,label:&str,mut r:Rect,c:u32,center:bool){
    unsafe{
        let old=SelectObject(dc,font);SetTextColor(dc,c);SetBkMode(dc,1);
        let s=w(label);DrawTextW(dc,s.as_ptr(),-1,&mut r,0x4|0x20|0x8000|0x800|if center{1}else{0});SelectObject(dc,old);
    }
}
pub fn icon_available()->bool{unsafe{!LoadIconW(GetModuleHandleW(ptr::null()),101usize as *const u16).is_null()}}
fn handoff(paths:&[PathBuf])->bool{
    unsafe{
        let class=w("ZenPad.Native.Window");
        let mut target=NULL;
        for _ in 0..30 {
            target=FindWindowW(class.as_ptr(),ptr::null());
            if !target.is_null(){break;}
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if target.is_null(){return false;}
        for path in paths{
            let units:Vec<u16>=path.as_os_str().encode_wide().collect();
            if units.is_empty()||units.len()>32767{return false;}
            let data=CopyData{tag:OPEN_PATH_TAG,bytes:(units.len()*2)as u32,data:units.as_ptr().cast()};
            let mut accepted=0usize;
            if SendMessageTimeoutW(target,WM_COPYDATA,0,&data as *const _ as L,3,3000,&mut accepted)==0||accepted!=1{return false;}
        }
        if IsIconic(target)!=0{ShowWindow(target,9);}
        SetForegroundWindow(target);
        true
    }
}
fn receive_path(lv:L)->L{
    if lv==0{return 0;}
    // WM_COPYDATA buffers are owned by Windows for the duration of delivery.
    let data=unsafe{&*(lv as *const CopyData)};
    if data.tag!=OPEN_PATH_TAG||data.data.is_null()||data.bytes==0||data.bytes>65534||data.bytes%2!=0{return 0;}
    let count=(data.bytes/2)as usize;
    let units:Vec<u16>=(0..count).map(|i|unsafe{data.data.cast::<u16>().add(i).read_unaligned()}).collect();
    if units.contains(&0){return 0;}
    let path=PathBuf::from(std::ffi::OsString::from_wide(&units));
    if !path.is_absolute(){return 0;}
    PENDING_PATHS.with(|q|{
        let Ok(mut q)=q.try_borrow_mut()else{return 0};
        if q.len()>=MAX_TABS{return 0;}
        q.push(path);1
    })
}
unsafe fn chrome_message(hwnd:H,m:u32,wv:W,lv:L)->Option<L>{
    if native_frame()&&m!=WM_GETMINMAXINFO{return None;}
    match m {
        0x85=>Some(0), // WM_NCPAINT: client owns every visible edge.
        0x86=>Some(1), // WM_NCACTIVATE: suppress classic nonclient border.
        WM_NCCALCSIZE if lv!=0=>{
            if IsZoomed(hwnd)!=0{
                let monitor=MonitorFromWindow(hwnd,2);
                let mut info=MonitorInfo{size:size_of::<MonitorInfo>()as u32,monitor:Rect::default(),work:Rect::default(),flags:0};
                if GetMonitorInfoW(monitor,&mut info)!=0{*(lv as *mut Rect)=info.work;}
            }
            Some(0)
        },
        WM_GETMINMAXINFO if lv!=0=>{
            let result=DefWindowProcW(hwnd,m,wv,lv);
            let dpi=GetDpiForWindow(hwnd).max(96) as i32;
            let info=&mut*(lv as *mut MinMaxInfo);
            info.min_track.x=640*dpi/96;info.min_track.y=360*dpi/96;
            Some(result)
        },
        WM_NCHITTEST=>{
            let mut p=Point{x:(lv as u16 as i16)as i32,y:((lv>>16)as u16 as i16)as i32};
            ScreenToClient(hwnd,&mut p);
            let mut r=Rect::default();GetClientRect(hwnd,&mut r);
            let dpi=GetDpiForWindow(hwnd).max(96);
            let border=(6*dpi as i32/96).max(4);
            if IsZoomed(hwnd)==0 {
                let (left,right,top,bottom)=(p.x<border,p.x>=r.right-border,p.y<border,p.y>=r.bottom-border);
                let hit=match(left,right,top,bottom){
                    (true,_,true,_)=>13,(_,true,true,_)=>14,(true,_,_,true)=>16,(_,true,_,true)=>17,
                    (true,_,_,_)=>10,(_,true,_,_)=>11,(_,_,true,_)=>12,(_,_,_,true)=>15,_=>0
                };
                if hit!=0{return Some(hit);}
            }
            if p.y<40*dpi as i32/96{
                let child=ChildWindowFromPointEx(hwnd,p,1|2|4);
                if child.is_null()||child==hwnd{return Some(2);}
                // ChildWindowFromPointEx returns the entire tab-strip HWND even
                // over its transparent hit-test regions. Inspect the actual tab
                // geometry rather than treating that whole surface as a button.
                if GetDlgCtrlID(child)==ID_TAB_STRIP as i32{
                    let mut q=p;MapWindowPoints(hwnd,child,&mut q,1);
                    let interactive=TAB_FRAME.with(|f|f.try_borrow().map(|f|f.hit(q.x,q.y).is_some()).unwrap_or(true));
                    if !interactive{return Some(2);}
                }
            }
            Some(1)
        },
        _=>None
    }
}
impl Drop for App{fn drop(&mut self){PALETTE.with(|cell|cell.set(Palette{dark:true,backdrop:false,editor:NULL,bar:NULL}));SCROLL_VIEW.with(|cell|cell.set(ScrollView{editor:NULL,model:ScrollModel::default()}));unsafe{for h in [self.font,self.ui_font,self.brush,self.bar_brush]{if !h.is_null(){DeleteObject(h);}}}}}
#[derive(Clone,Copy,PartialEq,Eq)]
struct ScrollView{editor:H,model:ScrollModel}
thread_local!{static LINE_METRIC:Cell<(H,u32,i32)>=const{Cell::new((NULL,0,0))};}
fn editor_line_height(edit:H)->i32{
    unsafe{
        let dpi=GetDpiForWindow(edit).max(96);let font=send(edit,WM_GETFONT,0,0)as H;
        let old=LINE_METRIC.with(Cell::get);
        if old.0==font&&old.1==dpi&&old.2>0{return old.2;}
        let mut height=(dpi*16/96)as i32;let dc=GetDC(edit);
        if !dc.is_null(){
            let old=if font.is_null(){NULL}else{SelectObject(dc,font)};let mut metrics:TextMetric=std::mem::zeroed();
            if GetTextMetricsW(dc,&mut metrics)!=0{height=metrics.height.max(1);}
            if !old.is_null(){SelectObject(dc,old);}ReleaseDC(edit,dc);
        }
        LINE_METRIC.with(|v|v.set((font,dpi,height)));height
    }
}
fn read_scroll(edit:H)->ScrollModel{
    if edit.is_null(){return ScrollModel::default();}
    unsafe{
        let mut format=Rect::default();
        send(edit,EM_GETRECT,0,&mut format as *mut _ as L);
        let line_height=editor_line_height(edit);
        ScrollModel{
            lines:send(edit,EM_GETLINECOUNT,0,0).clamp(1,i32::MAX as isize)as i32,
            page:((format.bottom-format.top)/line_height.max(1)).max(1),
            first:send(edit,EM_GETFIRSTVISIBLELINE,0,0).clamp(0,i32::MAX as isize)as i32,
        }
    }
}
fn update_scroll(bar:H,edit:H){
    let next=ScrollView{editor:edit,model:read_scroll(edit)};
    let old=SCROLL_VIEW.with(|v|v.replace(next));
    if old!=next{unsafe{InvalidateRect(bar,ptr::null(),0);}}
}
fn scroll_to(bar:H,view:ScrollView,first:i32){
    if view.editor.is_null(){return;}
    let target=first.clamp(0,view.model.max_first());
    let delta=target-view.model.first;
    if delta!=0{send(view.editor,EM_LINESCROLL,0,delta as L);}
    update_scroll(bar,view.editor);
}
// The EDIT control scrolls horizontally without a native scrollbar when
// ES_AUTOHSCROLL is set. Measure the longest logical line once per text/font
// change; scroll in the control's native average-character units.
#[derive(Clone,Copy)]
struct HorizontalMeasure{editor:H,font:H,extent:i32,unit:i32}
impl Default for HorizontalMeasure{fn default()->Self{Self{editor:NULL,font:NULL,extent:0,unit:1}}}
thread_local!{
    static HORIZ_MEASURE:Cell<HorizontalMeasure>=const{Cell::new(HorizontalMeasure{editor:NULL,font:NULL,extent:0,unit:1})};
    static HORIZ_VIEW:Cell<ScrollView>=const{Cell::new(ScrollView{editor:NULL,model:ScrollModel{lines:0,page:1,first:0}})};
    static HORIZ_HOVER:Cell<bool>=const{Cell::new(false)};
    static HORIZ_DRAG:Cell<Option<i32>>=const{Cell::new(None)};
}
fn horizontal_measure(edit:H)->HorizontalMeasure{
    let font=send(edit,WM_GETFONT,0,0)as H;
    let cached=HORIZ_MEASURE.with(Cell::get);
    if cached.editor==edit&&cached.font==font{return cached;}
    let mut result=HorizontalMeasure{editor:edit,font,extent:0,unit:1};
    unsafe{
        let dc=GetDC(edit);
        if !dc.is_null(){
            let old=if font.is_null(){NULL}else{SelectObject(dc,font)};
            let mut m:TextMetric=std::mem::zeroed();if GetTextMetricsW(dc,&mut m)!=0{result.unit=m.average_width.max(1);}
            for line in text(edit).split(['\r','\n']){
                let mut width=0i32;
                for (i,part) in line.split('\t').enumerate(){
                    if i>0{let tab=result.unit.saturating_mul(8);width=width.saturating_add(tab-width%tab);}
                    let chars:Vec<u16>=part.encode_utf16().collect();
                    for chunk in chars.chunks(8192){
                        let mut size=Point::default();
                        if GetTextExtentPoint32W(dc,chunk.as_ptr(),chunk.len()as i32,&mut size)!=0{width=width.saturating_add(size.x.max(0));}
                    }
                }
                result.extent=result.extent.max(width);
            }
            if !old.is_null(){SelectObject(dc,old);}ReleaseDC(edit,dc);
        }
    }
    HORIZ_MEASURE.with(|v|v.set(result));result
}
fn read_horizontal(edit:H)->ScrollModel{
    if edit.is_null(){return ScrollModel::default();}
    let m=horizontal_measure(edit);let mut r=Rect::default();send(edit,EM_GETRECT,0,&mut r as *mut _ as L);
    let page=(r.right-r.left).max(1);
    ScrollModel{lines:m.extent.max(page),page,first:rich_position(edit).x.max(0)}
}
fn update_horizontal(bar:H,edit:H){
    if bar.is_null(){return;}
    let next=ScrollView{editor:edit,model:read_horizontal(edit)};
    if HORIZ_VIEW.with(|v|v.replace(next))!=next{unsafe{InvalidateRect(bar,ptr::null(),0);}}
}
fn axis_view(horizontal:bool)->ScrollView{if horizontal{HORIZ_VIEW.with(Cell::get)}else{SCROLL_VIEW.with(Cell::get)}}
fn axis_drag(horizontal:bool)->Option<i32>{if horizontal{HORIZ_DRAG.with(Cell::get)}else{SCROLL_DRAG.with(Cell::get)}}
fn set_axis_drag(horizontal:bool,value:Option<i32>){if horizontal{HORIZ_DRAG.with(|v|v.set(value));}else{SCROLL_DRAG.with(|v|v.set(value));}}
fn axis_hover(horizontal:bool,value:Option<bool>)->bool{if horizontal{HORIZ_HOVER.with(|v|value.map_or_else(||v.get(),|n|v.replace(n)))}else{SCROLL_HOVER.with(|v|value.map_or_else(||v.get(),|n|v.replace(n)))}}
fn axis_scroll(bar:H,horizontal:bool,view:ScrollView,target:i32){
    if !horizontal{scroll_to(bar,view,target);return;}
    if view.editor.is_null(){return;}
    let current=read_horizontal(view.editor);
    let mut position=rich_position(view.editor);position.x=target.clamp(0,current.max_first());rich_scroll(view.editor,position);
    update_horizontal(bar,view.editor);
}
fn scrollbar_track(hwnd:H,horizontal:bool)->(i32,i32,i32){
    let mut r=Rect::default();unsafe{GetClientRect(hwnd,&mut r);}
    let dpi=unsafe{GetDpiForWindow(hwnd).max(96)}as i32;let padding=4*dpi/96;
    (padding,((if horizontal{r.right}else{r.bottom})-2*padding).max(0),(28*dpi/96).max(1))
}
unsafe extern "system" fn scrollbar_wnd(hwnd:H,m:u32,wv:W,lv:L)->L{
    let horizontal=GetDlgCtrlID(hwnd)==ID_HSCROLL as i32;
    let coord=if horizontal{(lv as u16 as i16)as i32}else{((lv>>16)as u16 as i16)as i32};
    match m{
        WM_ERASEBKGND=>1,
        WM_PAINT=>{
            let mut ps:PaintStruct=std::mem::zeroed();let dc=BeginPaint(hwnd,&mut ps);
            if !dc.is_null(){
                let mut r=Rect::default();GetClientRect(hwnd,&mut r);let p=palette();
                buffered(dc,ps.rect,|mem|{
                    paint(mem,r,p.bg());let view=axis_view(horizontal);
                    let hover=axis_hover(horizontal,None)||axis_drag(horizontal).is_some();
                    let(padding,track,minimum)=scrollbar_track(hwnd,horizontal);
                    if let Some((start,length))=view.model.thumb(track,minimum){
                        let dpi=GetDpiForWindow(hwnd).max(96)as i32;let cross=if horizontal{r.bottom}else{r.right};
                        let width=(if hover{8}else{4}*dpi/96).clamp(1,cross.max(1));let center=(cross-width)/2;
                        let rect=if horizontal{Rect{left:padding+start,right:padding+start+length,top:center,bottom:center+width}}else{Rect{left:center,right:center+width,top:padding+start,bottom:padding+start+length}};
                        rounded(mem,rect,p.thumb(hover),width);
                    }
                });
            }EndPaint(hwnd,&ps);0
        },
        WM_MOUSEMOVE=>{
            if !axis_hover(horizontal,Some(true)){let mut t=TrackMouse{size:size_of::<TrackMouse>()as u32,flags:2,hwnd,hover_time:0};TrackMouseEvent(&mut t);InvalidateRect(hwnd,ptr::null(),0);}
            if let Some(offset)=axis_drag(horizontal){let view=axis_view(horizontal);let(padding,track,minimum)=scrollbar_track(hwnd,horizontal);axis_scroll(hwnd,horizontal,view,view.model.line_at(coord-padding-offset,track,minimum));}0
        },
        WM_MOUSELEAVE=>{axis_hover(horizontal,Some(false));InvalidateRect(hwnd,ptr::null(),0);0},
        WM_LBUTTONDOWN=>{
            let view=axis_view(horizontal);let(padding,track,minimum)=scrollbar_track(hwnd,horizontal);let p=coord-padding;
            if let Some((start,length))=view.model.thumb(track,minimum){
                if p>=start&&p<start+length{set_axis_drag(horizontal,Some(p-start));SetCapture(hwnd);}
                else{let delta=if p<start{-view.model.page}else{view.model.page};axis_scroll(hwnd,horizontal,view,view.model.first.saturating_add(delta));}
                InvalidateRect(hwnd,ptr::null(),0);
            }0
        },
        WM_LBUTTONUP=>{set_axis_drag(horizontal,None);if GetCapture()==hwnd{ReleaseCapture();}InvalidateRect(hwnd,ptr::null(),0);0},
        WM_CAPTURECHANGED=>{set_axis_drag(horizontal,None);InvalidateRect(hwnd,ptr::null(),0);0},
        WM_MOUSEWHEEL=>{let owner=GetParent(hwnd);if !owner.is_null(){PostMessageW(owner,WM_ROUTE_WHEEL,wv,lv);}0},
        _=>DefWindowProcW(hwnd,m,wv,lv)
    }
}
fn queue_layout(hwnd:H){if !LAYOUT_PENDING.with(|p|p.replace(true)){unsafe{if PostMessageW(hwnd,WM_RELAYOUT,0,0)==0{LAYOUT_PENDING.with(|p|p.set(false));}}}}
fn repaint_all(hwnd:H){unsafe{if IsIconic(hwnd)==0{RedrawWindow(hwnd,ptr::null(),NULL,0x0001|0x0080);}}}
#[derive(Clone,PartialEq,Eq)]
struct TabVisual{index:usize,editor:H,title:String,dirty:bool,active:bool}
#[derive(PartialEq,Eq)]
struct TabFrame{rows:Vec<TabVisual>,tw:i32,dpi:i32,font:H,previous:bool,next:bool}
thread_local!{
    static TAB_FRAME:RefCell<TabFrame>=const{RefCell::new(TabFrame{rows:Vec::new(),tw:0,dpi:96,font:NULL,previous:false,next:false})};
    static TAB_HOVER:Cell<Option<u16>>=const{Cell::new(None)};
    static TAB_PRESS:Cell<Option<u16>>=const{Cell::new(None)};
    static TAB_DRAG:Cell<Option<TabDrag>>=const{Cell::new(None)};
    static TAB_ANIMATION:Cell<Option<TabAnimation>>=const{Cell::new(None)};
}
const TAB_DRAG_TIMER:usize=3;
#[derive(Clone,Copy)]
struct TabDrag{editor:H,start_x:i32,start_y:i32,x:i32,y:i32,started:bool}
fn tab_drag_target(frame:&TabFrame,x:i32,y:i32)->Option<(usize,i32)>{
    if y<0||y>=frame.sc(40)||frame.rows.is_empty()||x<0||x>frame.end()+frame.sc(29){return None;}
    for(i,row)in frame.rows.iter().enumerate(){
        let rect=frame.rect(i);
        if x<(rect.left+rect.right)/2{return Some((row.index,rect.left));}
    }
    Some((frame.rows.last()?.index+1,frame.end()))
}
fn cancel_tab_drag(strip:H){
    let had=TAB_DRAG.with(|d|d.replace(None)).is_some();
    TAB_PRESS.with(|p|p.set(None));
    if had&&!strip.is_null(){unsafe{KillTimer(strip,TAB_DRAG_TIMER);if GetCapture()==strip{ReleaseCapture();}InvalidateRect(strip,ptr::null(),0);}}
}
fn tab_drag_move(strip:H,x:i32,y:i32)->bool{
    let Some(mut drag)=TAB_DRAG.with(Cell::get)else{return false;};
    drag.x=x;drag.y=y;
    let threshold=TAB_FRAME.with(|f|f.borrow().sc(6).max(4));
    if !drag.started&&(x-drag.start_x).abs().max((y-drag.start_y).abs())>=threshold{
        drag.started=true;cancel_tab_animation(strip);unsafe{SetTimer(strip,TAB_DRAG_TIMER,180,0);}
    }
    TAB_DRAG.with(|d|d.set(Some(drag)));
    if drag.started{unsafe{InvalidateRect(strip,ptr::null(),0);}}drag.started
}
fn tab_drag_scroll(strip:H){
    let Some(d)=TAB_DRAG.with(Cell::get).filter(|d|d.started)else{return;};
    let id=TAB_FRAME.with(|f|{
        let f=f.borrow();if d.y<0||d.y>=f.sc(40){return 0;}
        if d.x>=0&&d.x<f.sc(28)&&f.previous{TAB_PREV}
        else if d.x>=f.end()&&d.x<f.end()+f.sc(29)&&f.next{TAB_NEXT}else{0}
    });
    if id!=0{send(unsafe{GetParent(strip)},WM_RUN_COMMAND,id as W,0);}
}
const TAB_ANIMATION_MS:u128=240;
const TAB_ANIMATION_TIMER:usize=2;
#[derive(Clone,Copy)]
struct TabAnimation{index:usize,started:std::time::Instant}
fn tab_animations_enabled()->bool{
    let mut enabled=1i32;
    // SPI_GETCLIENTAREAANIMATION: respect Windows accessibility preferences.
    unsafe{SystemParametersInfoW(0x1042,0,(&mut enabled as *mut i32).cast(),0);}
    enabled!=0
}
fn tab_animation_rect(index:usize)->Option<Rect>{
    TAB_FRAME.with(|f|{let f=f.borrow();f.rows.iter().position(|r|r.index==index&&r.active).map(|slot|f.rect(slot))})
}
fn cancel_tab_animation(strip:H){
    if let Some(old)=TAB_ANIMATION.with(|a|a.replace(None)){
        if !strip.is_null(){unsafe{KillTimer(strip,TAB_ANIMATION_TIMER);if let Some(r)=tab_animation_rect(old.index){InvalidateRect(strip,&r,0);}}}
    }
}
fn begin_tab_animation(strip:H,index:usize,enabled:bool){
    cancel_tab_animation(strip);
    if !enabled||strip.is_null(){return;}
    let Some(rect)=tab_animation_rect(index)else{return;};
    unsafe{
        if GetWindowLongW(GetParent(strip),-16)as u32&WS_VISIBLE==0||IsIconic(GetParent(strip))!=0{return;}
        if SetTimer(strip,TAB_ANIMATION_TIMER,16,0)==0{return;}
        TAB_ANIMATION.with(|a|a.set(Some(TabAnimation{index,started:std::time::Instant::now()})));
        InvalidateRect(strip,&rect,0);
    }
}
fn tab_animation_tick(strip:H){
    if let Some(a)=TAB_ANIMATION.with(Cell::get){
        if a.started.elapsed().as_millis()>=TAB_ANIMATION_MS||tab_animation_rect(a.index).is_none()||unsafe{IsIconic(GetParent(strip))}!=0{
            cancel_tab_animation(strip);
        }else if let Some(r)=tab_animation_rect(a.index){unsafe{InvalidateRect(strip,&r,0);}}
    }else{unsafe{KillTimer(strip,TAB_ANIMATION_TIMER);}}
}
fn tab_animation_progress(index:usize)->f32{
    TAB_ANIMATION.with(Cell::get).filter(|a|a.index==index).map(|a|{
        let t=(a.started.elapsed().as_secs_f32()/(TAB_ANIMATION_MS as f32/1000.0)).clamp(0.0,1.0);
        1.0-(1.0-t).powi(3)
    }).unwrap_or(1.0)
}
fn blend_color(from:u32,to:u32,t:f32)->u32{
    let channel=|shift:u32|{let a=((from>>shift)&255)as f32;let b=((to>>shift)&255)as f32;(a+(b-a)*t.clamp(0.0,1.0)).round()as u8};
    color(channel(0),channel(8),channel(16))
}
impl TabFrame{
    fn sc(&self,n:i32)->i32{n*self.dpi/96}
    fn rect(&self,slot:usize)->Rect{let x=self.sc(28)+slot as i32*self.tw;Rect{left:x,top:self.sc(5),right:x+self.tw-1,bottom:self.sc(40)}}
    fn close_rect(&self,slot:usize)->Rect{let r=self.rect(slot);Rect{left:r.right-self.sc(27),right:r.right-self.sc(4),top:self.sc(9),bottom:self.sc(31)}}
    fn end(&self)->i32{self.sc(28)+self.rows.len()as i32*self.tw}
    fn hit(&self,x:i32,y:i32)->Option<u16>{
        if y<self.sc(4)||y>=self.sc(40){return None;}
        if x>=0&&x<self.sc(28){return self.previous.then_some(TAB_PREV);}
        for(i,row)in self.rows.iter().enumerate(){
            let r=self.rect(i);if x>=r.left&&x<r.right{
                let c=self.close_rect(i);return Some(if x>=c.left&&x<c.right&&y>=c.top&&y<c.bottom{ID_TAB_CLOSE+row.index as u16}else{ID_TAB+row.index as u16});
            }
        }
        let end=self.end();
        if x>=end&&x<end+self.sc(29){return self.next.then_some(TAB_NEXT);}
        if x>=end+self.sc(29)&&x<end+self.sc(58){return Some(NEW);}
        None
    }
}
fn draw_tab_strip(dc:H,r:Rect,f:&TabFrame){
    let p=palette();paint(dc,r,p.top());
    let hover=TAB_HOVER.with(Cell::get);
    let pressed=TAB_PRESS.with(Cell::get);
    let drag=TAB_DRAG.with(Cell::get).filter(|d|d.started);
    let hot=if p.dark{color(51,61,78)}else{color(213,226,243)};
    for(i,row)in f.rows.iter().enumerate(){
        let r=f.rect(i);let close=f.close_rect(i);let id=ID_TAB+row.index as u16;let cid=ID_TAB_CLOSE+row.index as u16;
        if drag.is_some_and(|d|d.editor==row.editor){rounded(dc,r,hot,f.sc(9));}
        else if row.active{
            let progress=tab_animation_progress(row.index);
            let start=if p.dark{color(52,79,111)}else{color(182,214,248)};
            let surface=blend_color(start,p.bar(),progress);
            rounded(dc,r,surface,f.sc(12));
            paint(dc,Rect{top:r.bottom-f.sc(8),..r},surface);
            // Persistent active indicator; the opening animation expands it
            // without moving the hit targets or adjacent tabs.
            let center=(r.left+r.right)/2;
            let half=((r.right-r.left-2*f.sc(12)).max(2)as f32*(0.25+0.75*progress)*0.5).round()as i32;
            let accent=if p.dark{color(119,181,242)}else{color(35,109,185)};
            rounded(dc,Rect{left:center-half,top:r.bottom-f.sc(3),right:center+half,bottom:r.bottom-f.sc(1)},accent,f.sc(2).max(1));
        }else if hover==Some(id)||pressed==Some(id){rounded(dc,r,hot,f.sc(9));}
        else{paint(dc,Rect{left:r.right-1,right:r.right,top:r.top+f.sc(9),bottom:r.bottom-f.sc(9)},p.divider());}
        draw_label(dc,f.font,&row.title,Rect{left:r.left+f.sc(12),right:close.left-f.sc(3),..r},if row.active{p.fg()}else{p.muted()},false);
        let cx=(close.left+close.right)/2;let cy=(close.top+close.bottom)/2;let n=f.sc(4).max(2);
        if hover==Some(cid)||pressed==Some(cid){rounded(dc,close,hot,f.sc(7));}
        if row.dirty&&hover!=Some(cid)&&pressed!=Some(cid){circle(dc,cx,cy,f.sc(3),p.muted());}
        else if row.active||hover==Some(id)||hover==Some(cid)||pressed==Some(cid){stroke(dc,cx-n,cy-n,cx+n+1,cy+n+1,p.fg());stroke(dc,cx-n,cy+n,cx+n+1,cy-n-1,p.fg());}
    }
    if let Some(d)=drag{if let Some((_,x))=tab_drag_target(f,d.x,d.y){
        let accent=if p.dark{color(119,181,242)}else{color(35,109,185)};
        rounded(dc,Rect{left:x-1,top:f.sc(5),right:x+2,bottom:f.sc(36)},accent,2);
    }}
    let cy=f.sc(20);let end=f.end();
    for(id,x,visible)in [(TAB_PREV,f.sc(14),f.previous),(TAB_NEXT,end+f.sc(14),f.next),(NEW,end+f.sc(43),true)]{
        if !visible{continue;}
        if hover==Some(id)||pressed==Some(id){rounded(dc,Rect{left:x-f.sc(12),top:f.sc(6),right:x+f.sc(12),bottom:f.sc(34)},hot,f.sc(8));}
        let n=f.sc(5).max(2);
        match id{
            NEW=>{stroke(dc,x-n,cy,x+n+1,cy,p.fg());stroke(dc,x,cy-n,x,cy+n+1,p.fg());},
            TAB_PREV=>{stroke(dc,x+2,cy-n,x-3,cy,p.fg());stroke(dc,x-3,cy,x+3,cy+n+1,p.fg());},
            _=>{stroke(dc,x-2,cy-n,x+3,cy,p.fg());stroke(dc,x+3,cy,x-3,cy+n+1,p.fg());}
        }
    }
}
unsafe extern "system" fn tab_strip_wnd(h:H,m:u32,wv:W,lv:L)->L{
    let x=(lv as u16 as i16)as i32;let y=((lv>>16)as u16 as i16)as i32;
    match m{
        WM_ERASEBKGND=>1,
        WM_PAINT=>{let mut ps:PaintStruct=std::mem::zeroed();let dc=BeginPaint(h,&mut ps);
            if !dc.is_null(){let mut r=Rect::default();GetClientRect(h,&mut r);TAB_FRAME.with(|f|{if let Ok(f)=f.try_borrow(){buffered(dc,ps.rect,|mem|draw_tab_strip(mem,r,&f));}});}EndPaint(h,&ps);0},
        WM_MOUSEMOVE=>{if tab_drag_move(h,x,y){return 0;}let hit=TAB_FRAME.with(|f|f.borrow().hit(x,y));if TAB_HOVER.with(|c|c.replace(hit))!=hit{InvalidateRect(h,ptr::null(),0);}
            let mut t=TrackMouse{size:size_of::<TrackMouse>()as u32,flags:2,hwnd:h,hover_time:0};TrackMouseEvent(&mut t);0},
        WM_TIMER if wv==TAB_ANIMATION_TIMER=>{tab_animation_tick(h);0},
        WM_TIMER if wv==TAB_DRAG_TIMER=>{tab_drag_scroll(h);0},
        WM_DESTROY=>{cancel_tab_drag(h);cancel_tab_animation(h);0},
        WM_MOUSELEAVE=>{TAB_HOVER.with(|c|c.set(None));InvalidateRect(h,ptr::null(),0);0},
        WM_LBUTTONDOWN=>{
            let(hit,editor)=TAB_FRAME.with(|f|{let f=f.borrow();let hit=f.hit(x,y);let editor=hit.and_then(|id|f.rows.iter().find(|r|ID_TAB+r.index as u16==id)).map(|r|r.editor);(hit,editor)});
            TAB_PRESS.with(|c|c.set(hit));
            TAB_DRAG.with(|d|d.set(editor.map(|editor|TabDrag{editor,start_x:x,start_y:y,x,y,started:false})));
            if hit.is_some(){SetCapture(h);InvalidateRect(h,ptr::null(),0);}0
        },
        WM_LBUTTONUP=>{
            let drag=TAB_DRAG.with(|d|d.replace(None));
            let hit=TAB_FRAME.with(|f|f.borrow().hit(x,y));let press=TAB_PRESS.with(|c|c.replace(None));
            KillTimer(h,TAB_DRAG_TIMER);if GetCapture()==h{ReleaseCapture();}
            if let Some(d)=drag.filter(|d|d.started){
                if let Some((boundary,_))=TAB_FRAME.with(|f|tab_drag_target(&f.borrow(),x,y)){
                    send(GetParent(h),WM_TAB_REORDER,d.editor as W,boundary as L);
                }
            }else if hit==press{if let Some(id)=hit{PostMessageW(GetParent(h),WM_RUN_COMMAND,id as W,0);}}
            InvalidateRect(h,ptr::null(),0);0
        },
        WM_CAPTURECHANGED=>{TAB_DRAG.with(|d|d.set(None));KillTimer(h,TAB_DRAG_TIMER);TAB_PRESS.with(|c|c.set(None));InvalidateRect(h,ptr::null(),0);0},
        0x001f=>{cancel_tab_drag(h);0},
        WM_MOUSEWHEEL=>{PostMessageW(GetParent(h),WM_ROUTE_WHEEL,wv,lv);0},
        WM_KEYDOWN=>{let id=match wv{37=>PREV,39=>NEXT,46=>CLOSE,_=>0};if id!=0{PostMessageW(GetParent(h),WM_RUN_COMMAND,id as W,0);0}else{DefWindowProcW(h,m,wv,lv)}},
        WM_NCHITTEST=>{let parent=GetParent(h);let mut p=Point{x,y};ScreenToClient(parent,&mut p);if !native_frame()&&IsZoomed(parent)==0&&p.y<6*GetDpiForWindow(parent).max(96)as i32/96{return -1;}
            let mut q=Point{x,y};ScreenToClient(h,&mut q);
            if TAB_FRAME.with(|f|f.borrow().hit(q.x,q.y)).is_none(){return -1;}1},
        _=>DefWindowProcW(h,m,wv,lv)
    }
}
fn register_tab_strip(inst:H)->bool{
    let class=w("ZenPad.TabStrip");let wc=WndClass{style:0,proc:Some(tab_strip_wnd),cbClsExtra:0,cbWndExtra:0,instance:inst,icon:NULL,cursor:unsafe{LoadCursorW(NULL,32512usize as *const u16)},background:NULL,menu:ptr::null(),class:class.as_ptr()};unsafe{RegisterClassW(&wc)!=0}
}
fn register_scrollbar(inst:H)->bool{
    let class=w("ZenPad.Scrollbar");
    let wc=WndClass{style:0,proc:Some(scrollbar_wnd),cbClsExtra:0,cbWndExtra:0,instance:inst,icon:NULL,cursor:unsafe{LoadCursorW(NULL,32512usize as *const u16)},background:NULL,menu:ptr::null(),class:class.as_ptr()};
    unsafe{RegisterClassW(&wc)!=0}
}

unsafe extern "system" fn wnd(hwnd:H,m:u32,wv:W,lv:L)->L{
    if m==WM_CREATE{return 0;}
    if m==WM_COMMAND&&(wv&0xffff)as u16==ID_EDITOR&&(wv>>16)as u16==EN_CHANGE&&lv!=0{mark_edit(lv as H);return 0;}
    if m==WM_COPYDATA{return receive_path(lv);}
    if m==0x007b&&rich(wv as H)&&IsChild(hwnd,wv as H)!=0{PostMessageW(hwnd,WM_EDITOR_CONTEXT,wv,lv);return 0;}
    if m==0x104&&wv==0x73{PostMessageW(hwnd,WM_CLOSE,0,0);return 0;}
    if m==WM_MOUSEWHEEL{PostMessageW(hwnd,WM_ROUTE_WHEEL,wv,lv);return 0;}
    if m==0x02e0&&lv!=0{let r=&*(lv as *const Rect);DPI_PENDING.with(|p|p.set(true));SetWindowPos(hwnd,NULL,r.left,r.top,r.right-r.left,r.bottom-r.top,0x14);queue_layout(hwnd);return 0;}
    if m==WM_SIZE{if wv!=1{queue_layout(hwnd);}return 0;}
    if m==WM_REPAINT_CONTROL{let child=wv as H;if IsChild(hwnd,child)!=0{InvalidateRect(child,ptr::null(),0);}return 0;}
    if m==0x0232{queue_layout(hwnd);return 0;}
    // Handle paint messages before borrowing APP: edit/status repaint can be reentrant.
    if m==WM_ERASEBKGND{return 1;}
    if m==WM_PAINT{let mut ps:PaintStruct=std::mem::zeroed();let dc=BeginPaint(hwnd,&mut ps);if !dc.is_null(){buffered(dc,ps.rect,|mem|paint_chrome(hwnd,mem,palette()));}EndPaint(hwnd,&ps);return 0;}
    if matches!(m,WM_CTLCOLOREDIT|WM_CTLCOLORSTATIC){
        let p=palette();let dc=wv as H;
        let id=if lv!=0{GetDlgCtrlID(lv as H)}else{0};
        let status=(ID_STATUS as i32..ID_STATUS as i32+4).contains(&id);
        let brush=if status{p.bar}else{p.editor};
        if !brush.is_null(){
            SetTextColor(dc,if status{p.muted()}else{p.fg()});
            SetBkColor(dc,if status{p.bar()}else{p.bg()});
            return brush as L;
        }
    }
    if let Some(result)=chrome_message(hwnd,m,wv,lv){return result;}
    // Synchronous child-control notifications can reenter the parent while its
    // state is borrowed. Ignore such notifications; the timer reconciles text.
    let result=APP.with(|cell|{let Ok(mut a)=cell.try_borrow_mut()else{
        // An owner-drawn child can repaint while its label/layout is changing.
        // Defer that draw rather than letting the system paint a white button.
        if m==WM_DRAWITEM&&lv!=0{let item=&*(lv as *const DrawItem);PostMessageW(hwnd,WM_REPAINT_CONTROL,item.hwnd as W,0);return Some(1);}
        return None
    };let Some(a)=a.as_mut()else{return None};match m{WM_TAB_REORDER=>{if lv>=0{a.reorder_tab(wv as H,lv as usize);}Some(0)},WM_EDITOR_CONTEXT=>{a.editor_context(wv as H,lv);if let Some(step)=CONTEXT_TEST_NEXT.with(|v|v.replace(None)){PostMessageW(hwnd,WM_SMOKE_STEP,step,0);}Some(0)},WM_ROUTE_WHEEL=>{a.wheel(wv,lv);Some(0)},WM_RELAYOUT=>{LAYOUT_PENDING.with(|v|v.set(false));if IsIconic(hwnd)==0{if DPI_PENDING.with(|v|v.replace(false)){a.fonts();}a.layout();a.status();repaint_all(hwnd);}Some(0)},WM_COMMAND=>{let id=(wv&0xffff)as u16;let code=(wv>>16)as u16;if id==ID_EDITOR{if code==0x602&&!a.scrollbar.is_null(){update_scroll(a.scrollbar,a.editors[a.s.active]);}}else if matches!(id,ID_FIND|ID_REPLACE|ID_GOTO){if code==EN_CHANGE{a.panel_feedback(if a.find_mode==3{"Enter a document line number."}else{"Enter: next · Shift+Enter: previous"});}}else{PostMessageW(hwnd,WM_RUN_COMMAND,id as W,lv);}Some(0)},WM_RUN_COMMAND=>{if a.command(wv as u16){DestroyWindow(hwnd);}Some(0)},WM_TIMER=>{a.flush_pending();let pending=PENDING_PATHS.with(|q|std::mem::take(&mut *q.borrow_mut()));for path in pending{if a.settings_open{a.show_settings(false);}a.open(path);}if a.theme==0&&a.ticks%20==0{let dark=system_dark();if a.s.dark!=dark{a.s.dark=dark;a.fonts();}}if let Some(event)=update::poll(){if a.update_event(event){DestroyWindow(hwnd);return Some(0);}}a.status();a.ticks+=1;if a.ticks>=20{a.ticks=0;a.persist(false);}Some(0)},WM_DRAWITEM=>{if lv!=0{let d=&*(lv as *const DrawItem);buffered(d.dc,d.rect,|dc|{let item=DrawItem{ctl_type:d.ctl_type,ctl_id:d.ctl_id,item_id:d.item_id,item_action:d.item_action,item_state:d.item_state,hwnd:d.hwnd,dc,rect:d.rect,item_data:d.item_data};paint(dc,item.rect,palette().bar());a.draw(&item);});}Some(1)},WM_DROPFILES=>{let drop=wv as H;let count=DragQueryFileW(drop,u32::MAX,ptr::null_mut(),0);for i in 0..count.min(MAX_TABS as u32){let n=DragQueryFileW(drop,i,ptr::null_mut(),0);if n>0&&n<32768{let mut b=vec![0u16;n as usize+1];DragQueryFileW(drop,i,b.as_mut_ptr(),b.len()as u32);a.open(PathBuf::from(std::ffi::OsString::from_wide(&b[..n as usize])));}}DragFinish(drop);Some(0)},WM_CLOSE=>{if a.quit(){DestroyWindow(hwnd);}Some(0)},_=>None}});
    if m==WM_DESTROY{KillTimer(hwnd,1);PostQuitMessage(0);return 0;}result.unwrap_or_else(||DefWindowProcW(hwnd,m,wv,lv))
}
fn shortcut(msg:&Msg)->Option<u16>{if msg.message!=WM_KEYDOWN{return None;}let ctrl=unsafe{GetKeyState(0x11)<0};let shift=unsafe{GetKeyState(0x10)<0};let alt=unsafe{GetKeyState(0x12)<0};if SETTINGS_VISIBLE.with(Cell::get){return if msg.wParam==27{Some(SETTINGS_BACK)}else{None};}if !ctrl{return if msg.wParam==0x76{Some(SPELL)}else if msg.wParam==0x72{Some(if shift{FINDPREV}else{FINDNEXT})}else if msg.wParam==27&&SEARCH_PANEL.with(|p|p.borrow().mode!=0){Some(HIDEFIND)}else{None};}match msg.wParam{0x4e=>Some(if shift{NEW_WINDOW}else{NEW}),0x4f=>Some(OPEN),0x50=>Some(PRINT),0x53=>Some(if alt{SAVE_ALL}else if shift{SAVEAS}else{SAVE}),0x57=>Some(if shift{WINDOW_CLOSE}else{CLOSE}),0x46=>Some(FIND),0x48=>Some(REPLACE),0x47=>Some(GOTO),0x41=>Some(SELECTALL),0x5a=>Some(if shift{REDO}else{UNDO}),0x59=>Some(REDO),0xbb|0x6b=>Some(FONTPLUS),0xbd|0x6d=>Some(FONTMINUS),0x09=>Some(if shift{PREV}else{NEXT}),_=>None}}
pub fn run(){run_impl(false);}
pub fn ui_self_test(){
    let root=std::env::temp_dir().join(format!("zenpad-ui-smoke-{}",std::process::id()));
    std::fs::create_dir(&root).expect("create isolated test directory");
    TEST_ROOT.with(|r|*r.borrow_mut()=Some(root.clone()));
    notepad::smoke_fixture(&root.join("notepad-fixture")).expect("write synthetic Notepad fixtures");
    run_impl(true);
    let bytes=core::read_limited(&root.join("session.bin"),MAX_SESSION).expect("read test recovery");
    let saved=Session::deserialize(&bytes).expect("decode test recovery");
    assert_eq!(saved.docs.len(),1);assert_eq!(saved.docs[0].text,"second synthetic tab");
    std::fs::remove_dir_all(root).expect("clean test directory");
}
#[repr(C)]
struct MemoryCounters{size:u32,faults:u32,peak_working:usize,working:usize,quota_peak_paged:usize,quota_paged:usize,quota_peak_nonpaged:usize,quota_nonpaged:usize,pagefile:usize,peak_pagefile:usize,private:usize}
#[link(name="psapi")]extern "system"{fn GetProcessMemoryInfo(process:H,info:*mut MemoryCounters,size:u32)->i32;}
#[link(name="kernel32")]extern "system"{fn GetProcessTimes(process:H,created:*mut u64,exited:*mut u64,kernel:*mut u64,user:*mut u64)->i32;}
fn memory_counters()->Option<MemoryCounters>{
    let mut m:MemoryCounters=unsafe{std::mem::zeroed()};m.size=size_of::<MemoryCounters>()as u32;
    (unsafe{GetProcessMemoryInfo(GetCurrentProcess(),&mut m,m.size)}!=0).then_some(m)
}
fn cpu_time()->Option<u64>{let(mut a,mut b,mut k,mut u)=(0,0,0,0);(unsafe{GetProcessTimes(GetCurrentProcess(),&mut a,&mut b,&mut k,&mut u)}!=0).then_some(k.saturating_add(u))}
struct Benchmark{start:std::time::Instant,visible:Option<std::time::Instant>,startup_us:u128,cpu:Option<u64>,reads:u64}
thread_local!{static BENCHMARK:RefCell<Option<Benchmark>>=const{RefCell::new(None)};static BENCHMARK_DONE:Cell<bool>=const{Cell::new(false)};}
pub fn ui_benchmark(){
    let root=std::env::temp_dir().join(format!("zenpad-benchmark-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
    std::fs::create_dir(&root).expect("isolated benchmark directory");TEST_ROOT.with(|v|*v.borrow_mut()=Some(root.clone()));
    write_pref("spell-check",0).unwrap();write_pref("autocorrect",0).unwrap();
    BENCHMARK.with(|v|*v.borrow_mut()=Some(Benchmark{start:std::time::Instant::now(),visible:None,startup_us:0,cpu:None,reads:0}));
    run_impl(true);
    let _=std::fs::remove_dir_all(root);
    if !BENCHMARK_DONE.with(Cell::get){std::process::exit(1);}
}
fn benchmark_visible()->bool{
    BENCHMARK.with(|v|{let mut v=v.borrow_mut();let Some(b)=v.as_mut()else{return false;};
        let now=std::time::Instant::now();b.startup_us=now.duration_since(b.start).as_micros();b.visible=Some(now);b.cpu=cpu_time();b.reads=TEXT_READS.with(Cell::get);true})
}
fn benchmark_tick(hwnd:H){
    let ready=BENCHMARK.with(|v|v.borrow().as_ref().and_then(|b|b.visible).is_some_and(|t|t.elapsed()>=std::time::Duration::from_secs(1)));
    if !ready{return;}
    let b=BENCHMARK.with(|v|v.borrow_mut().take()).unwrap();
    let elapsed=b.visible.unwrap().elapsed().as_micros();
    let cpu_us=cpu_time().zip(b.cpu).map(|(now,before)|now.saturating_sub(before)/10);
    let idle_reads=TEXT_READS.with(Cell::get).saturating_sub(b.reads);
    let idle_memory=memory_counters();
    let result=APP.with(|v|{
        let mut v=v.borrow_mut();let a=v.as_mut().unwrap();let h=a.editors[a.s.active];
        let sample="ZenPad Unicode 😀 sample line\r\n".repeat(32_000);
        let start=std::time::Instant::now();set(h,&sample);a.flush_pending();a.status();let load_us=start.elapsed().as_micros();
        assert_eq!(a.s.docs[a.s.active].text,sample);
        send(h,EM_SETSEL,0,0);let reads=TEXT_READS.with(Cell::get);let start=std::time::Instant::now();
        for _ in 0..32{replace_selection(h,"x");}
        let typing_us=start.elapsed().as_micros();let start=std::time::Instant::now();a.flush_pending();a.status();let sync_us=start.elapsed().as_micros();
        assert!(a.s.docs[a.s.active].text.starts_with(&"x".repeat(32)));
        let reads=TEXT_READS.with(Cell::get).saturating_sub(reads);
        let memory=memory_counters();
        let metric=|n:Option<usize>|n.map(|v|v.to_string()).unwrap_or_else(||"unavailable".into());
        format!("startup_to_first_paint_us={}\nidle_interval_us={elapsed}\nidle_cpu_us={}\nidle_full_text_reads={idle_reads}\nidle_working_set_bytes={}\nidle_private_bytes={}\ndocument_bytes={}\nlarge_document_load_and_sync_us={load_us}\n32_native_insertions_us={typing_us}\ncoalesced_sync_us={sync_us}\n32_insertions_full_text_reads={reads}\nlarge_document_working_set_bytes={}\nlarge_document_private_bytes={}\npeak_working_set_bytes={}\n",b.startup_us,cpu_us.map(|v|v.to_string()).unwrap_or_else(||"unavailable".into()),metric(idle_memory.as_ref().map(|m|m.working)),metric(idle_memory.as_ref().map(|m|m.private)),sample.len(),metric(memory.as_ref().map(|m|m.working)),metric(memory.as_ref().map(|m|m.private)),metric(memory.as_ref().map(|m|m.peak_working)))
    });
    std::fs::write("zenpad-ui-benchmark.txt",result).expect("write benchmark report");
    BENCHMARK_DONE.with(|v|v.set(true));unsafe{DestroyWindow(hwnd);}
}
fn run_impl(smoke:bool){
    std::panic::set_hook(Box::new(|info|{if let Some(p)=session_path(){if let Some(dir)=p.parent(){let _=std::fs::create_dir_all(dir);let line=info.location().map(|l|format!("ZenPad {} panic at {}:{}:{}\n",env!("CARGO_PKG_VERSION"),l.file(),l.line(),l.column())).unwrap_or_else(||"ZenPad panic (location unavailable)\n".into());let _=std::fs::write(dir.join("crash.log"),line);}}}));
let args:Vec<_>=std::env::args_os().skip(1).collect();
if !smoke&&args.first().is_some_and(|a|a=="--workspace"){
    let Some(id)=args.get(1).and_then(|a|a.to_str()).filter(|id|valid_workspace(id))else{error(NULL,"Invalid workspace");return;};
    if workspace_root().is_none_or(|p|!p.join(id).join("session.bin").is_file()){error(NULL,"Saved window not found.");return;}
    WORKSPACE.with(|v|*v.borrow_mut()=Some(id.to_owned()));
}
let paths:Vec<PathBuf>=if smoke||secondary(){Vec::new()}else{args.into_iter().take(MAX_TABS).filter_map(|p|std::path::absolute(PathBuf::from(p)).ok()).collect()};unsafe{let mutex_name=if smoke{format!("Local\\ZenPad-smoke-{}",std::process::id())}else if let Some(id)=WORKSPACE.with(|v|v.borrow().clone()){format!("Local\\ZenPad-Workspace-{id}")}else{"Local\\ZenPad-Session-v1".into()};let mutex=CreateMutexW(NULL,0,w(&mutex_name).as_ptr());if mutex.is_null(){error(NULL,"Cannot initialize session lock");return;}if GetLastError()==183{CloseHandle(mutex);if secondary(){error(NULL,"That saved window is already open.");return;}if !handoff(&paths){error(NULL,"Could not open files in the running ZenPad window. Please open them from File → Open.");}return;}if SetProcessDpiAwarenessContext((-4isize)as H)==0{SetProcessDPIAware();}if LoadLibraryExW(w("msftedit.dll").as_ptr(),NULL,0x800).is_null(){error(NULL,"Windows RichEdit is unavailable. Session recovery has not been changed.");CloseHandle(mutex);return;}let inst=GetModuleHandleW(ptr::null());if !register_popup(inst)||!register_scrollbar(inst)||!register_tab_strip(inst)||!register_preview(inst){error(NULL,"Could not register ZenPad scrollbar");CloseHandle(mutex);return;}let class=w(if secondary(){"ZenPad.Native.Secondary"}else{"ZenPad.Native.Window"});let wc=WndClass{style:3|8,proc:Some(wnd),cbClsExtra:0,cbWndExtra:0,instance:inst,icon:LoadIconW(inst,101usize as *const u16),cursor:LoadCursorW(NULL,32512usize as *const u16),background:NULL,menu:ptr::null(),class:class.as_ptr()};if RegisterClassW(&wc)==0{error(NULL,"Could not register ZenPad window");CloseHandle(mutex);return;}NATIVE_FRAME.with(|v|v.set(!smoke&&pref("native-frame",0,1)!=0));let style=if native_frame(){0x00cf0000|WS_CLIPCHILDREN}else{ZENPAD_WINDOW_STYLE};let hwnd=CreateWindowExW(0x40000,class.as_ptr(),w("ZenPad").as_ptr(),style,i32::MIN,i32::MIN,1100,700,NULL,NULL,inst,NULL);if hwnd.is_null(){error(NULL,"Could not create ZenPad window");CloseHandle(mutex);return;}SetWindowPos(hwnd,NULL,0,0,0,0,0x27);let mut app=App::new(hwnd);for p in paths{app.open(p);}APP.with(|c|*c.borrow_mut()=Some(app));DragAcceptFiles(hwnd,1);SetTimer(hwnd,1,250,0);ShowWindow(hwnd,5);InvalidateRect(hwnd,ptr::null(),1);UpdateWindow(hwnd);if benchmark_visible(){}else if smoke{PostMessageW(hwnd,WM_SMOKE_STEP,0,0);}else if !secondary(){request_update(false);if pref("notepad-import-complete",0,1)==0{PostMessageW(hwnd,WM_COMMAND,AUTO_IMPORT as W,0);}}let mut msg:Msg=std::mem::zeroed();while GetMessageW(&mut msg,NULL,0,0)>0{if smoke&&msg.message==WM_SMOKE_STEP{smoke_step(hwnd,msg.wParam);continue;}if msg.message==WM_KEYDOWN&&msg.wParam==27&&TAB_DRAG.with(|d|d.get().is_some()){let strip=APP.with(|c|c.borrow().as_ref().map(|a|a.tab_strip).unwrap_or(NULL));cancel_tab_drag(strip);continue;}if msg.message==WM_KEYDOWN&&msg.wParam==0x75{APP.with(|c|{if let Some(a)=c.borrow().as_ref(){let focus=GetFocus();let next=if a.settings_open{a.button(SETTINGS_BACK)}else if focus==a.editors[a.s.active]{a.tab_strip}else if focus==a.tab_strip{a.button(FILEMENU)}else{a.editors[a.s.active]};SetFocus(next);}});continue;}if msg.message==WM_KEYDOWN&&msg.wParam==9&&GetKeyState(0x11)>=0{let next=APP.with(|c|{let c=c.borrow();let a=c.as_ref()?;let focus=GetFocus();if a.editors.contains(&focus){None}else{let next=GetNextDlgTabItem(hwnd,focus,i32::from(GetKeyState(0x10)<0));(!next.is_null()).then_some(next)}});if let Some(next)=next{SetFocus(next);continue;}}if msg.message==WM_MOUSEWHEEL&&(msg.hwnd==hwnd||IsChild(hwnd,msg.hwnd)!=0){send(hwnd,WM_ROUTE_WHEEL,msg.wParam,msg.lParam);continue;}if let Some(id)=shortcut(&msg){let in_find=APP.with(|c|c.borrow().as_ref().is_some_and(|a|GetFocus()==a.find||GetFocus()==a.replacement||GetFocus()==a.goto));if !in_find||!matches!(id,SELECTALL|UNDO|REDO){SendMessageW(hwnd,WM_COMMAND,id as W,0);continue;}}if !SETTINGS_VISIBLE.with(Cell::get)&&msg.message==WM_KEYDOWN&&msg.wParam==13{let in_find=APP.with(|c|c.borrow().as_ref().is_some_and(|a|GetFocus()==a.find||GetFocus()==a.replacement||GetFocus()==a.goto));if in_find{let id=APP.with(|c|{let a=c.borrow();let a=a.as_ref().unwrap();if a.find_mode==3{GOTO_ACTION}else if GetFocus()==a.replacement{REPLACEONE}else if GetKeyState(0x10)<0{FINDPREV}else{FINDNEXT}});SendMessageW(hwnd,WM_COMMAND,id as W,0);continue;}}if msg.message==0x102&&msg.wParam==32&&GetKeyState(0x11)>=0&&GetKeyState(0x12)>=0{let corrected=APP.with(|c|c.borrow_mut().as_mut().is_some_and(|a|a.autocorrect_space(msg.hwnd)));if corrected{continue;}}TranslateMessage(&msg);DispatchMessageW(&msg);if msg.message==WM_TIMER&&msg.hwnd==hwnd{benchmark_tick(hwnd);}if PAINT_PENDING.with(|p|p.replace(false)){repaint_all(hwnd);}}APP.with(|c|c.borrow_mut().take());CloseHandle(mutex);}}

// Exercise the actual Win32 message loop, button notifications and session
// persistence, with isolated synthetic data. No real Notepad records are read.
fn wheel_test_value(delta:i16)->W{(delta as u16 as W)<<16}
fn wheel_test_point(hwnd:H,x:i32,y:i32)->L{let mut p=Point{x,y};unsafe{ClientToScreen(hwnd,&mut p);}((p.y as u16 as usize)<<16|p.x as u16 as usize)as L}
fn smoke_tab_click(strip:H,id:u16){
    let point=TAB_FRAME.with(|f|{let f=f.borrow();let i=f.rows.iter().position(|r|ID_TAB_CLOSE+r.index as u16==id).unwrap();let r=f.close_rect(i);let x=(r.left+r.right)/2;let y=(r.top+r.bottom)/2;assert_eq!(f.hit(x,y),Some(id));((y as usize)<<16|x as usize)as L});
    send(strip,WM_LBUTTONDOWN,0,point);send(strip,WM_LBUTTONUP,0,point);
}
unsafe fn smoke_step(hwnd:H,step:usize){
    match step{
        0=>{send(hwnd,WM_COMMAND,AUTO_IMPORT as W,0);},
        1=>{
            let strip=APP.with(|c|{let a=c.borrow();let a=a.as_ref().unwrap();assert_eq!(a.s.docs.len(),3);assert_eq!(a.s.docs[1].text,"first synthetic tab");assert_eq!(a.s.docs[2].text,"second synthetic tab");a.tab_strip});
            smoke_tab_click(strip,ID_TAB_CLOSE+1);
        },
        2=>{
            let strip=APP.with(|c|{let a=c.borrow();let a=a.as_ref().unwrap();assert_eq!(a.s.docs.len(),2);assert_eq!(a.s.docs[1].text,"second synthetic tab");a.tab_strip});
            smoke_tab_click(strip,ID_TAB_CLOSE);
        },
        3=>{
            APP.with(|c|{let a=c.borrow();let a=a.as_ref().unwrap();assert_eq!(a.s.docs.len(),1);assert_eq!(a.s.docs[0].text,"second synthetic tab");assert_eq!(a.editors.len(),1);assert_eq!(a.baseline.len(),1);});
            send(hwnd,WM_COMMAND,SETMENU as W,0);
        },
        4=>{
            APP.with(|c|{let a=c.borrow();let a=a.as_ref().unwrap();assert!(a.settings_open);assert_eq!(a.settings_offset,0);});
            let row=APP.with(|c|c.borrow().as_ref().unwrap().settings_rows[0]);
            PostMessageW(row,WM_MOUSEWHEEL,wheel_test_value(-120),0);
        },
        5=>{
            APP.with(|c|assert!(c.borrow().as_ref().unwrap().settings_offset>0));
            send(hwnd,WM_COMMAND,SETTINGS_BACK as W,0);
        },
        6=>{send(hwnd,WM_COMMAND,WRAP as W,0);},
        7=>{
            let edit=APP.with(|c|c.borrow().as_ref().unwrap().editors[0]);
            let body=(0..300).map(|i|format!("Wheel test line {i}\r\n")).collect::<String>();
            set(edit,&body);select(edit,0,0);
            send(edit,EM_LINESCROLL,0,-10000);
            assert_eq!(read_scroll(edit).first,0);
            PostMessageW(edit,WM_MOUSEWHEEL,wheel_test_value(-120),wheel_test_point(hwnd,100,160));
        },
        8=>{
            let (edit,bar)=APP.with(|c|{let a=c.borrow();let a=a.as_ref().unwrap();(a.editors[0],a.scrollbar)});
            assert_eq!(read_scroll(edit).first,3);
            PostMessageW(bar,WM_MOUSEWHEEL,wheel_test_value(-120),wheel_test_point(hwnd,100,160));
        },
        9=>{
            let edit=APP.with(|c|c.borrow().as_ref().unwrap().editors[0]);
            assert_eq!(read_scroll(edit).first,6);
            PostMessageW(edit,WM_MOUSEWHEEL,wheel_test_value(120),wheel_test_point(hwnd,100,160));
        },
        10=>{
            let edit=APP.with(|c|c.borrow().as_ref().unwrap().editors[0]);
            assert_eq!(read_scroll(edit).first,3);
            let paragraph="word ".repeat(100);
            set(edit,&paragraph);select(edit,17,17);
            APP.with(|c|{let mut c=c.borrow_mut();let a=c.as_mut().unwrap();a.sync();if !a.s.wrap{a.toggle_wrap();}let h=a.editors[0];assert!(read_scroll(h).lines>1);assert_eq!(text(h),paragraph);assert_eq!(selection(h),(17,17));a.toggle_wrap();let h=a.editors[0];assert_eq!(read_scroll(h).lines,1,"ordinary unwrapped line must remain one display line");assert_eq!(text(h),paragraph);assert_eq!(selection(h),(17,17));assert_eq!(GetWindowLongW(h,-16)as u32&(WS_HSCROLL|WS_VSCROLL),0);let model=read_horizontal(h);assert!(model.max_first()>0,"long line must have horizontal overflow");axis_scroll(a.hscroll,true,ScrollView{editor:h,model},model.max_first().min(80));assert!(read_horizontal(h).first>0,"horizontal scrolling must move text");rich_scroll(h,Point{x:0,y:0});set(h,"second synthetic tab");select(h,0,0);a.sync();});
            APP.with(|c|{let mut c=c.borrow_mut();let a=c.as_mut().unwrap();a.sync();for _ in 0..24{a.append(Document::default(),None);}
                let index=a.s.active;assert_eq!(index,24);assert!(tab_animation_rect(index).is_some(),"new tab must be visible");
                begin_tab_animation(a.tab_strip,index,true);assert!(TAB_ANIMATION.with(Cell::get).is_some(),"new-tab animation must start");
                assert!(tab_animation_progress(index)>=0.0&&tab_animation_progress(index)<=1.0);
                TAB_ANIMATION.with(|v|v.set(Some(TabAnimation{index,started:std::time::Instant::now()-std::time::Duration::from_millis(250)})));
                tab_animation_tick(a.tab_strip);assert!(TAB_ANIMATION.with(Cell::get).is_none(),"animation timer must stop");
                begin_tab_animation(a.tab_strip,index,false);assert!(TAB_ANIMATION.with(Cell::get).is_none(),"reduced motion must disable animation");
                assert_eq!(blend_color(color(0,0,0),color(100,200,240),0.5),color(50,100,120));
                a.activate(0);});
            let tab=APP.with(|c|c.borrow().as_ref().unwrap().tab_strip);
            let dpi=GetDpiForWindow(hwnd).max(96)as i32;
            PostMessageW(tab,WM_MOUSEWHEEL,wheel_test_value(-120),wheel_test_point(hwnd,100*dpi/96,20*dpi/96));
        },
        11=>{
            APP.with(|c|{let a=c.borrow();let a=a.as_ref().unwrap();assert_eq!(a.s.active,0);assert_eq!(a.offset,1);});
            send(hwnd,WM_COMMAND,TAB_PREV as W,0);
        },
        12=>{
            APP.with(|c|{let a=c.borrow();let a=a.as_ref().unwrap();assert_eq!(a.offset,0);assert_eq!(a.s.active,0);});
            // Exercise the real parent and child hit-test paths with overflowing tabs.
            let (strip,caption)=APP.with(|c|{let c=c.borrow();let a=c.as_ref().unwrap();(a.tab_strip,a.button(MINIMIZE))});
            let mut r=Rect::default();GetClientRect(strip,&mut r);
            let dpi=GetDpiForWindow(hwnd).max(96)as i32;
            let y=20*dpi/96;
            let blank=wheel_test_point(strip,r.right-8*dpi/96,y);
            assert_eq!(send(strip,WM_NCHITTEST,0,blank),-1,"empty strip must pass through");
            assert_eq!(send(hwnd,WM_NCHITTEST,0,blank),2,"empty strip must drag window");
            let (tab,close)=TAB_FRAME.with(|f|{let f=f.borrow();let r=f.rect(0);let c=f.close_rect(0);((r.left+8*dpi/96,y),((c.left+c.right)/2,(c.top+c.bottom)/2))});
            for (x,y) in [tab,close]{let p=wheel_test_point(strip,x,y);assert_eq!(send(strip,WM_NCHITTEST,0,p),1);assert_eq!(send(hwnd,WM_NCHITTEST,0,p),1);}
            let p=wheel_test_point(caption,20*dpi/96,y);assert_eq!(send(hwnd,WM_NCHITTEST,0,p),1,"caption buttons remain interactive");
            assert_eq!(send(hwnd,WM_NCHITTEST,0,wheel_test_point(hwnd,100*dpi/96,1)),12,"top edge remains resizable");
            ShowWindow(hwnd,3);
        },
        13=>{assert_ne!(IsZoomed(hwnd),0);ShowWindow(hwnd,9);},
        14=>{assert_eq!(IsZoomed(hwnd),0);ShowWindow(hwnd,6);},
        15=>{assert_ne!(IsIconic(hwnd),0);ShowWindow(hwnd,9);},
        16=>{
            assert_eq!(IsIconic(hwnd),0);
            APP.with(|c|{let mut c=c.borrow_mut();let a=c.as_mut().unwrap();for _ in 0..24{a.activate(a.s.docs.len()-1);a.close_tab();}a.activate(0);assert_eq!(text(a.editors[0]),"second synthetic tab");});
            APP.with(|c|{let mut c=c.borrow_mut();let a=c.as_mut().unwrap();let h=a.editors[0];set(h,"first x\r\nsecond x");a.sync();a.open_search(2);set(a.find,"x");set(a.replacement,"z");a.search(REPLACEALL);assert_eq!(text(h),"first z\r\nsecond z");a.open_search(3);set(a.goto,"2");a.go_to_line();assert_eq!(selection(h),(9,9));assert_eq!(a.find_mode,0);set(h,"local writing tools");select(h,0,5);a.writing_tool(WRITE_UPPER);assert_eq!(text(h),"LOCAL writing tools");send(h,EM_UNDO,0,0);assert_eq!(text(h),"local writing tools");send(h,0x0454,0,0);assert_eq!(text(h),"LOCAL writing tools");send(h,EM_UNDO,0,0);assert_eq!(text(h),"local writing tools");
                set(h,"😀\r\nhello\r\n");assert_eq!(text(h),"😀\r\nhello\r\n");select(h,4,9);assert_eq!(selection(h),(4,9));replace_selection(h,"world");assert_eq!(text(h),"😀\r\nworld\r\n");let old=h;a.toggle_wrap();assert_eq!(a.editors[0],old);assert_eq!(text(h),"😀\r\nworld\r\n");send(h,EM_UNDO,0,0);assert_eq!(text(h),"😀\r\nhello\r\n");rich_proofing(h,true);assert_ne!(send(h,0x0479,0,0)&0x0800,0);rich_proofing(h,false);assert_eq!(send(h,0x0479,0,0)&0x0800,0);a.refresh_proofing();
                assert_eq!(size_of::<GetTextEx>(),28);assert_eq!(size_of::<LogFont>(),92);assert_eq!(size_of::<ChooseFont>(),104);assert_eq!(size_of::<PrintDialog>(),120);
                set(h,"CAT catfish cat");select(h,0,0);write_pref("match-case",0).unwrap();write_pref("whole-word",1).unwrap();a.open_search(2);set(a.find,"cat");set(a.replacement,"dog");a.search(REPLACEALL);assert_eq!(text(h),"dog catfish dog");a.find_mode=0;a.layout();set(h,"second synthetic tab");select(h,0,0);a.sync();});
            let edit=APP.with(|c|c.borrow().as_ref().unwrap().editors[0]);
            CONTEXT_TEST_CHOICE.with(|v|v.set(Some(SELECTALL as i32)));
            CONTEXT_TEST_NEXT.with(|v|v.set(Some(17)));
            send(edit,0x0205,0,10|(10<<16)); // actual right-button release on RichEdit
            return;
        },
        17=>{
            let edit=APP.with(|c|c.borrow().as_ref().unwrap().editors[0]);
            assert_eq!(selection(edit),(0,"second synthetic tab".encode_utf16().count()));
            CONTEXT_TEST_CHOICE.with(|v|v.set(Some(DELETE_SELECTION as i32)));
            CONTEXT_TEST_NEXT.with(|v|v.set(Some(18)));
            send(edit,0x007b,edit as W,-1); // keyboard context menu
            return;
        },
        18=>{
            let edit=APP.with(|c|c.borrow().as_ref().unwrap().editors[0]);
            assert_eq!(text(edit),"");
            send(edit,EM_UNDO,0,0);assert_eq!(text(edit),"second synthetic tab");
            select(edit,0,0);
            let(strip,first,second)=APP.with(|c|{let mut c=c.borrow_mut();let a=c.as_mut().unwrap();a.sync();
                a.append(Document{text:"drag-test".into(),..Document::default()},Some(123));let second=a.editors[1];select(second,0,4);replace_selection(second,"DRAG");a.sync();a.activate(0);(a.tab_strip,a.editors[0],second)});
            let (start,end,y)=TAB_FRAME.with(|f|{let f=f.borrow();let a=f.rect(0);let b=f.rect(1);(a.left+f.sc(12),b.right-f.sc(4),f.sc(18))});
            let pack=|x:i32,y:i32|((y as usize)<<16|x as usize)as L;
            send(strip,WM_LBUTTONDOWN,0,pack(start,y));send(strip,WM_MOUSEMOVE,1,pack(end,y));
            assert!(TAB_DRAG.with(Cell::get).is_some_and(|d|d.started));
            send(strip,WM_LBUTTONUP,0,pack(end,y));
            APP.with(|c|{let c=c.borrow();let a=c.as_ref().unwrap();assert_eq!(a.editors,[second,first]);assert_eq!(a.s.active,1);assert_eq!(a.s.docs[0].text,"DRAG-test");assert_eq!(a.baseline[0],Some(123));assert_eq!(a.s.docs[1].text,"second synthetic tab");});
            let (start,end,y)=TAB_FRAME.with(|f|{let f=f.borrow();let a=f.rect(1);let b=f.rect(0);(a.left+f.sc(12),b.left+f.sc(4),f.sc(18))});
            send(strip,WM_LBUTTONDOWN,0,pack(start,y));send(strip,WM_MOUSEMOVE,1,pack(end,y));cancel_tab_drag(strip);send(strip,WM_LBUTTONUP,0,pack(end,y));
            APP.with(|c|{let mut c=c.borrow_mut();let a=c.as_mut().unwrap();assert_eq!(a.editors,[second,first]);a.activate(0);send(second,EM_UNDO,0,0);assert_eq!(text(second),"drag-test");a.sync();a.close_tab();assert_eq!(a.editors,[first]);assert_eq!(text(first),"second synthetic tab");
                let id=create_workspace(&a.s).unwrap();assert!(valid_workspace(&id));
                let path=workspace_root().unwrap().join(&id).join("session.bin");let copy=Session::deserialize(&core::read_limited(&path,MAX_SESSION).unwrap()).unwrap();
                assert_eq!(copy.docs[0].text,"second synthetic tab");
                WORKSPACE.with(|v|*v.borrow_mut()=Some(id));assert_eq!(session_path(),Some(path));assert_ne!(session_path(),primary_session_path());assert_eq!(pref_path("theme"),primary_session_path().map(|p|p.with_file_name("theme")));WORKSPACE.with(|v|v.borrow_mut().take());
                let p=markdown::render("# Title\n**hello**").unwrap();assert_eq!(p.text,"Title\rhello");assert_eq!(p.spans.len(),2);
                let margins=Rect{left:600,top:700,right:800,bottom:900};save_margins(margins).unwrap();let read=page_margins();assert_eq!([read.left,read.top,read.right,read.bottom],[600,700,800,900]);
                a.flush_pending();let reads=TEXT_READS.with(Cell::get);for _ in 0..8{replace_selection(first,"x");}assert!(pending_edit(first));assert_eq!(TEXT_READS.with(Cell::get),reads);a.flush_pending();assert_eq!(TEXT_READS.with(Cell::get),reads+1);assert_eq!(a.s.docs[0].text,text(first));set(first,"second synthetic tab");select(first,0,0);a.flush_pending();assert!(a.persist(true));let p=session_path().unwrap();assert_eq!(Session::deserialize(&core::read_limited(&p,MAX_SESSION).unwrap()).unwrap().docs[0].text,"second synthetic tab");
            });
            send(hwnd,WM_CLOSE,0,0);return;
        },
        _=>panic!("invalid smoke step")
    }
    PostMessageW(hwnd,WM_SMOKE_STEP,step+1,0);
}

// Independent popup state: no APP borrow during nested message dispatch.
struct Popup {
    hwnd:H, owner:H, items:Vec<(i32,String)>, message:Option<String>,
    selected:usize, result:Option<i32>, font:H, dpi:i32, width:i32,height:i32
}
thread_local!{static POPUP:RefCell<Option<Popup>>=const{RefCell::new(None)};static CONTEXT_TEST_CHOICE:Cell<Option<i32>>=const{Cell::new(None)};static CONTEXT_TEST_NEXT:Cell<Option<usize>>=const{Cell::new(None)};}
fn popup_rect(p:&Popup,i:usize)->Rect{
    let sc=|n:i32|n*p.dpi/96;
    if p.message.is_some(){
        let gap=sc(8);let available=p.width-sc(36)-gap*(p.items.len()as i32-1);
        let wide=available/p.items.len().max(1)as i32;
        let x=sc(18)+i as i32*(wide+gap);
        Rect{left:x,top:p.height-sc(54),right:x+wide,bottom:p.height-sc(16)}
    }else{Rect{left:sc(5),top:sc(5)+i as i32*sc(32),right:p.width-sc(5),bottom:sc(5)+(i as i32+1)*sc(32)}}
}
fn popup_hit(p:&Popup,x:i32,y:i32)->Option<usize>{
    (0..p.items.len()).find(|&i|{let r=popup_rect(p,i);x>=r.left&&x<r.right&&y>=r.top&&y<r.bottom})
}
unsafe extern "system" fn popup_wnd(hwnd:H,m:u32,wv:W,lv:L)->L{
    if m==WM_ERASEBKGND{return 1;}
    if m==WM_PAINT{
        let mut ps:PaintStruct=std::mem::zeroed();let dc=BeginPaint(hwnd,&mut ps);
        if !dc.is_null(){POPUP.with(|cell|{if let Ok(b)=cell.try_borrow(){if let Some(p)=b.as_ref(){
            let colors=palette();let sc=|n:i32|n*p.dpi/96;
            paint(dc,Rect{left:0,top:0,right:p.width,bottom:p.height},colors.divider());
            rounded(dc,Rect{left:1,top:1,right:p.width-1,bottom:p.height-1},colors.bar(),sc(12));
            if let Some(message)=p.message.as_ref(){
                draw_label(dc,p.font,"ZenPad",Rect{left:sc(20),top:sc(8),right:p.width-sc(20),bottom:sc(36)},colors.fg(),false);
                let mut r=Rect{left:sc(20),top:sc(48),right:p.width-sc(20),bottom:p.height-sc(64)};
                let old=SelectObject(dc,p.font);SetTextColor(dc,colors.fg());SetBkMode(dc,1);
                DrawTextW(dc,w(message).as_ptr(),-1,&mut r,0x10|0x800);SelectObject(dc,old);
            }
            for (i,(id,label)) in p.items.iter().enumerate(){
                let r=popup_rect(p,i);
                if (*id!=0&&p.selected==i)||p.message.is_some(){
                    let fill=if p.selected==i{if colors.dark{color(61,74,94)}else{color(204,221,244)}}else{colors.bg()};
                    rounded(dc,r,fill,sc(7));
                }
                if p.message.is_some(){draw_label(dc,p.font,label,r,colors.fg(),true);}
                else{
                    let (name,key)=label.split_once('\t').unwrap_or((label.as_str(),""));
                    let text_rect=Rect{left:r.left+sc(12),right:r.right-sc(if key.is_empty(){12}else{112}),..r};
                    draw_label(dc,p.font,name,text_rect,if *id==0{colors.muted()}else{colors.fg()},false);
                    let mut kr=Rect{left:r.right-sc(112),right:r.right-sc(10),..r};
                    let old=SelectObject(dc,p.font);SetTextColor(dc,colors.muted());SetBkMode(dc,1);
                    DrawTextW(dc,w(key).as_ptr(),-1,&mut kr,2|4|0x20|0x800);SelectObject(dc,old);
                }
            }
        }}});}
        EndPaint(hwnd,&ps);return 0;
    }
    if matches!(m,WM_MOUSEMOVE|WM_LBUTTONDOWN|WM_LBUTTONUP|WM_KEYDOWN|WM_CLOSE|0x0006){
        POPUP.with(|cell|{if let Ok(mut b)=cell.try_borrow_mut(){if let Some(p)=b.as_mut(){
            let x=(lv as u16 as i16)as i32;let y=((lv>>16)as u16 as i16)as i32;
            match m{
                WM_MOUSEMOVE=>{if let Some(i)=popup_hit(p,x,y){if p.selected!=i{p.selected=i;InvalidateRect(hwnd,ptr::null(),0);}}},
                WM_LBUTTONDOWN=>{if popup_hit(p,x,y).is_none()&&p.message.is_none(){p.result=Some(0);}},
                WM_LBUTTONUP=>{if let Some(i)=popup_hit(p,x,y){if p.items[i].0!=0{p.result=Some(p.items[i].0);}}},
                WM_KEYDOWN=>match wv{
                    27=>p.result=Some(if p.message.is_some(){2}else{0}),
                    13|32=>p.result=p.items.get(p.selected).filter(|x|x.0!=0).map(|x|x.0),
                    9|39|40=>{for _ in 0..p.items.len(){p.selected=(p.selected+1)%p.items.len().max(1);if p.items[p.selected].0!=0{break;}}InvalidateRect(hwnd,ptr::null(),0);},
                    37|38=>{for _ in 0..p.items.len(){p.selected=(p.selected+p.items.len().saturating_sub(1))%p.items.len().max(1);if p.items[p.selected].0!=0{break;}}InvalidateRect(hwnd,ptr::null(),0);},
                    _=>{}
                },
                WM_CLOSE=>p.result=Some(if p.message.is_some(){2}else{0}),
                0x0006 if wv&0xffff==0&&p.message.is_none()=>p.result=Some(0),
                _=>{}
            }
        }}});
        return 0;
    }
    DefWindowProcW(hwnd,m,wv,lv)
}
enum PreviewBody{Markdown{edit:H},Print{editor:H,printer:H,area:Rect,page:Rect,ranges:Vec<(i32,i32)>,index:usize,meta:H}}
thread_local!{static PREVIEW_BODY:RefCell<Option<PreviewBody>>=const{RefCell::new(None)};}
fn register_preview(inst:H)->bool{
    let name=w("ZenPad.Preview");let wc=WndClass{style:0,proc:Some(preview_wnd),cbClsExtra:0,cbWndExtra:0,instance:inst,icon:NULL,cursor:unsafe{LoadCursorW(NULL,32512usize as *const u16)},background:NULL,menu:ptr::null(),class:name.as_ptr()};
    unsafe{RegisterClassW(&wc)!=0}
}
fn preview_window(owner:H,title:&str)->H{
    let dpi=unsafe{GetDpiForWindow(owner).max(96)}as i32;let sc=|n:i32|n*dpi/96;
    let mut r=Rect::default();unsafe{GetWindowRect(owner,&mut r);}
    let width=sc(760).min((r.right-r.left).max(sc(480)));let height=sc(740).min((r.bottom-r.top).max(sc(420)));
    unsafe{CreateWindowExW(0x80,w("ZenPad.Preview").as_ptr(),w(title).as_ptr(),0xcf0000|WS_CLIPCHILDREN,(r.left+r.right-width)/2,(r.top+r.bottom-height)/2,width,height,owner,NULL,GetModuleHandleW(ptr::null()),NULL)}
}
fn preview_loop(owner:H,hwnd:H,focus:H){
    unsafe{
        let previous=GetFocus();EnableWindow(owner,0);ShowWindow(hwnd,5);SetActiveWindow(hwnd);SetFocus(focus);InvalidateRect(hwnd,ptr::null(),0);UpdateWindow(hwnd);
        let mut msg:Msg=std::mem::zeroed();let mut quit=None;
        while IsWindow(hwnd)!=0{
            let n=GetMessageW(&mut msg,NULL,0,0);
            if n<=0{if n==0{quit=Some(msg.wParam as i32);}break;}
            if msg.message==WM_KEYDOWN&&msg.wParam==27{DestroyWindow(hwnd);break;}
            TranslateMessage(&msg);DispatchMessageW(&msg);
        }
        if IsWindow(hwnd)!=0{DestroyWindow(hwnd);}
        EnableWindow(owner,1);SetActiveWindow(owner);if IsWindow(previous)!=0{SetFocus(previous);}
        if let Some(code)=quit{PostQuitMessage(code);}
    }
}
fn markdown_preview_dialog(owner:H,font:H,preview:&markdown::Preview)->Result<(),String>{
    let hwnd=preview_window(owner,"Markdown preview — read only");if hwnd.is_null(){return Err("Could not open preview.".into());}
    let edit=child(hwnd,"RICHEDIT50W","",918,WS_TABSTOP|ES_MULTILINE|ES_AUTOVSCROLL|WS_VSCROLL);
    if edit.is_null(){unsafe{DestroyWindow(hwnd);}return Err("Could not create Markdown preview.".into());}
    send(edit,WM_SETFONT,font as W,0);theme_editor(edit,palette().dark);rich_colors(edit);set(edit,&preview.text);
    let mut base=CharFormatW{size:size_of::<CharFormatW>()as u32,mask:0,effects:0,height:0,offset:0,color:0,charset:1,pitch:0,face:[0;32]};
    for span in &preview.spans{
        send(edit,EM_SETSEL,span.start,span.end as L);
        base.mask=0;base.effects=0;
        match span.style{
            markdown::Style::Heading(level)=>{base.mask=0x80000000|1;base.effects=1;base.height=(26-i32::from(level)*2).max(14)*20;},
            markdown::Style::Bold=>{base.mask=1;base.effects=1;},
            markdown::Style::Italic=>{base.mask=2;base.effects=2;},
            markdown::Style::Code=>{base.mask=0x20000000;base.face=[0;32];for(i,c)in "Consolas".encode_utf16().enumerate(){base.face[i]=c;}},
            markdown::Style::Quote=>{base.mask=0x40000000;base.color=palette().muted();}
        }
        send(edit,0x0444,1,&base as *const _ as L);
    }
    send(edit,EM_SETSEL,0,0);send(edit,0x00cf,1,0); // EM_SETREADONLY
    PREVIEW_BODY.with(|p|*p.borrow_mut()=Some(PreviewBody::Markdown{edit}));
    let mut r=Rect::default();unsafe{GetClientRect(hwnd,&mut r);}mv(edit,12,12,r.right-24,r.bottom-24);show(edit,true);
    preview_loop(owner,hwnd,edit);PREVIEW_BODY.with(|p|p.borrow_mut().take());Ok(())
}
fn preview_meta(editor:H,printer:H,area:Rect,page:Rect,range:(i32,i32))->H{
    let dx=unsafe{GetDeviceCaps(printer,88)};let dy=unsafe{GetDeviceCaps(printer,90)};
    if dx<=0||dy<=0{return NULL;}
    let width=unsafe{GetDeviceCaps(printer,8)};let height=unsafe{GetDeviceCaps(printer,10)};
    let frame=Rect{left:0,top:0,right:(i64::from(width)*2540/i64::from(dx))as i32,bottom:(i64::from(height)*2540/i64::from(dy))as i32};
    unsafe{
        let dc=CreateEnhMetaFileW(printer,ptr::null(),&frame,ptr::null());if dc.is_null(){return NULL;}
        let fr=FormatRange{dc,target:printer,area,page,start:range.0,end:range.1};let next=send(editor,0x0439,1,&fr as *const _ as L);
        send(editor,0x0439,0,0);let meta=CloseEnhMetaFile(dc);
        if next<=range.0 as L&&!meta.is_null(){DeleteEnhMetaFile(meta);NULL}else{meta}
    }
}
fn print_preview_dialog(owner:H,editor:H,printer:H,area:Rect,page:Rect)->Result<(),String>{
    let end=rich_units(editor).len()as i32;let mut start=0;let mut ranges=Vec::new();
    while start<end&&ranges.len()<5000{
        let fr=FormatRange{dc:printer,target:printer,area,page,start,end};
        let next=send(editor,0x0439,0,&fr as *const _ as L).min(end as L)as i32;
        if next<=start{break;}ranges.push((start,next));start=next;
    }
    send(editor,0x0439,0,0);
    if start!=end||ranges.is_empty(){return Err("Could not paginate document within the preview page limit.".into());}
    let meta=preview_meta(editor,printer,area,page,ranges[0]);if meta.is_null(){return Err("Printer could not render the preview.".into());}
    let hwnd=preview_window(owner,"Print preview — page 1");if hwnd.is_null(){unsafe{DeleteEnhMetaFile(meta);}return Err("Could not open preview.".into());}
    PREVIEW_BODY.with(|p|*p.borrow_mut()=Some(PreviewBody::Print{editor,printer,area,page,ranges,index:0,meta}));
    preview_loop(owner,hwnd,hwnd);
    if let Some(PreviewBody::Print{meta,..})=PREVIEW_BODY.with(|p|p.borrow_mut().take()){unsafe{if !meta.is_null(){DeleteEnhMetaFile(meta);}}}
    Ok(())
}
unsafe extern "system" fn preview_wnd(hwnd:H,m:u32,wv:W,lv:L)->L{
    match m{
        WM_ERASEBKGND=>1,
        WM_SIZE=>{PREVIEW_BODY.with(|p|{if let Some(PreviewBody::Markdown{edit})=p.borrow().as_ref(){let mut r=Rect::default();GetClientRect(hwnd,&mut r);mv(*edit,12,12,r.right-24,r.bottom-24);}});InvalidateRect(hwnd,ptr::null(),0);0},
        WM_PAINT=>{
            let mut ps:PaintStruct=std::mem::zeroed();let dc=BeginPaint(hwnd,&mut ps);let mut r=Rect::default();GetClientRect(hwnd,&mut r);
            if !dc.is_null(){buffered(dc,ps.rect,|mem|{
                let p=palette();paint(mem,r,p.bg());
                PREVIEW_BODY.with(|v|{if let Some(PreviewBody::Print{printer,ranges,index,meta,..})=v.borrow().as_ref(){
                    let pw=GetDeviceCaps(*printer,8).max(1)as f64;let ph=GetDeviceCaps(*printer,10).max(1)as f64;
                    let scale=((r.right-40).max(1)as f64/pw).min((r.bottom-65).max(1)as f64/ph);
                    let width=(pw*scale)as i32;let height=(ph*scale)as i32;
                    let left=(r.right-width)/2;let top=12;let sheet=Rect{left,top,right:left+width,bottom:top+height};
                    paint(mem,sheet,0xffffff);if !meta.is_null(){PlayEnhMetaFile(mem,*meta,&sheet);}
                    let font=CreateFontW(-14,0,0,0,400,0,0,0,1,0,0,5,0,w("Segoe UI").as_ptr());
                    draw_label(mem,font,&format!("← Previous    Page {} of {}    Next →    ·    Esc to close",index+1,ranges.len()),Rect{left:0,top:r.bottom-40,right:r.right,bottom:r.bottom},p.fg(),true);DeleteObject(font);
                }});
            });}EndPaint(hwnd,&ps);0
        },
        WM_KEYDOWN if matches!(wv,37|39|33|34|36|35)=>{
            PREVIEW_BODY.with(|v|{if let Some(PreviewBody::Print{editor,printer,area,page,ranges,index,meta})=v.borrow_mut().as_mut(){
                let next=match wv{37|33=>index.saturating_sub(1),36=>0,35=>ranges.len()-1,_=>(*index+1).min(ranges.len()-1)};
                if next!=*index{let new=preview_meta(*editor,*printer,*area,*page,ranges[next]);if !new.is_null(){DeleteEnhMetaFile(*meta);*meta=new;*index=next;InvalidateRect(hwnd,ptr::null(),0);}}
            }});0
        },
        WM_LBUTTONUP=>{
            let mut r=Rect::default();GetClientRect(hwnd,&mut r);let y=((lv>>16)as u16 as i16)as i32;let x=(lv as u16 as i16)as i32;
            if y>=r.bottom-45{PostMessageW(hwnd,WM_KEYDOWN,if x<r.right/2{37}else{39},0);}0
        },
        WM_CLOSE=>{DestroyWindow(hwnd);0},
        _=>DefWindowProcW(hwnd,m,wv,lv)
    }
}
fn register_popup(inst:H)->bool{
    let name=w("ZenPad.ThemedPopup");
    let wc=WndClass{style:0,proc:Some(popup_wnd),cbClsExtra:0,cbWndExtra:0,instance:inst,icon:NULL,cursor:unsafe{LoadCursorW(NULL,32512usize as *const u16)},background:NULL,menu:ptr::null(),class:name.as_ptr()};
    unsafe{RegisterClassW(&wc)!=0}
}
fn themed_menu(owner:H,anchor:H,items:Vec<(i32,String)>)->Option<i32>{
    if items.is_empty(){return Some(0);}
    popup(owner,anchor,None,items)
}
fn themed_dialog(owner:H,message:&str,flags:u32)->Option<i32>{
    let items=match flags&15{
        3=>vec![(6,"Save".into()),(7,"Don't save".into()),(2,"Cancel".into())],
        4=>vec![(6,"Yes".into()),(7,"No".into())],
        _=>vec![(1,"OK".into())]
    };
    popup(owner,NULL,Some(message.to_owned()),items)
}
fn popup(owner:H,anchor:H,message:Option<String>,items:Vec<(i32,String)>)->Option<i32>{popup_at(owner,anchor,message,items,None)}
fn popup_at(owner:H,anchor:H,message:Option<String>,items:Vec<(i32,String)>,position:Option<Point>)->Option<i32>{
    if POPUP.with(|p|p.borrow().is_some()){return None;}
    unsafe{
        let dpi=GetDpiForWindow(owner).max(96)as i32;let sc=|n:i32|n*dpi/96;
        let dialog=message.is_some();let mut outer=Rect::default();GetWindowRect(owner,&mut outer);
        let mut bounds=MonitorInfo{size:size_of::<MonitorInfo>()as u32,monitor:Rect::default(),work:Rect::default(),flags:0};
        if GetMonitorInfoW(MonitorFromWindow(owner,2),&mut bounds)==0{return None;}
        let width=if dialog{sc(480)}else{sc(340)};
        let font=CreateFontW(-sc(14),0,0,0,400,0,0,0,1,0,0,5,0,w("Segoe UI").as_ptr());
        if font.is_null(){return None;}
        let height=if let Some(msg)=message.as_ref(){
            let dc=GetDC(owner);let old=SelectObject(dc,font);
            let mut r=Rect{left:0,top:0,right:width-sc(40),bottom:0};
            DrawTextW(dc,w(msg).as_ptr(),-1,&mut r,0x400|0x10|0x800);
            SelectObject(dc,old);ReleaseDC(owner,dc);
            (r.bottom+sc(126)).clamp(sc(176),(bounds.work.bottom-bounds.work.top-sc(20)).max(sc(176)))
        }else{sc(10+items.len()as i32*32)};
        let (mut x,mut y)=if dialog{((outer.left+outer.right-width)/2,(outer.top+outer.bottom-height)/2)}else if let Some(p)=position{(p.x,p.y)}else{
            let mut r=Rect::default();GetWindowRect(anchor,&mut r);(r.left,if r.bottom+height>bounds.work.bottom{r.top-height}else{r.bottom})
        };
        x=x.clamp(bounds.work.left,(bounds.work.right-width).max(bounds.work.left));
        y=y.clamp(bounds.work.top,(bounds.work.bottom-height).max(bounds.work.top));
        let hwnd=CreateWindowExW(0x80,w("ZenPad.ThemedPopup").as_ptr(),w("ZenPad").as_ptr(),0x80000000,x,y,width,height,owner,NULL,GetModuleHandleW(ptr::null()),NULL);
        if hwnd.is_null(){DeleteObject(font);return None;}
        let rounded=2i32;DwmSetWindowAttribute(hwnd,33,(&rounded as *const i32).cast(),4);
        let border=palette().divider();DwmSetWindowAttribute(hwnd,34,(&border as *const u32).cast(),4);
        let old_focus=GetFocus();
        let selected=items.iter().position(|x|x.0!=0).unwrap_or(0);
        POPUP.with(|p|*p.borrow_mut()=Some(Popup{hwnd,owner,items,message,selected,result:None,font,dpi,width,height}));
        EnableWindow(owner,0);ShowWindow(hwnd,5);SetActiveWindow(hwnd);SetFocus(hwnd);InvalidateRect(hwnd,ptr::null(),0);UpdateWindow(hwnd);
        if !dialog{SetCapture(hwnd);}
        // Exercise the actual popup dispatch in the isolated GUI smoke test.
        if TEST_ROOT.with(|r|r.borrow().is_some())&&position.is_some(){
            if let Some(choice)=CONTEXT_TEST_CHOICE.with(|v|v.replace(None)){
                POPUP.with(|v|{let mut v=v.borrow_mut();let p=v.as_mut().unwrap();p.selected=p.items.iter().position(|i|i.0==choice).expect("context menu command missing");});
                PostMessageW(hwnd,WM_KEYDOWN,13,0);
            }else{PostMessageW(hwnd,WM_KEYDOWN,27,0);}
        }
        let mut msg:Msg=std::mem::zeroed();let mut quit=None;
        loop{
            if POPUP.with(|p|p.borrow().as_ref().is_none_or(|p|p.result.is_some())){break;}
            let result=GetMessageW(&mut msg,NULL,0,0);
            if result<=0{if result==0{quit=Some(msg.wParam as i32);}break;}
            TranslateMessage(&msg);DispatchMessageW(&msg);
        }
        if GetCapture()==hwnd{ReleaseCapture();}
        let result=POPUP.with(|p|p.borrow_mut().take()).and_then(|p|p.result).unwrap_or(0);
        EnableWindow(owner,1);DestroyWindow(hwnd);DeleteObject(font);
        SetActiveWindow(owner);if IsWindow(old_focus)!=0{SetFocus(old_focus);}else{SetFocus(owner);}
        InvalidateRect(owner,ptr::null(),1);
        if let Some(code)=quit{PostQuitMessage(code);}
        Some(result)
    }
}
