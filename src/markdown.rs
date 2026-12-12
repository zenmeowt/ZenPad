//! Bounded, non-destructive Markdown preview. Unsupported syntax stays literal.
//! All user text is plain text, never HTML, RTF, executable links, or OLE.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Style{Heading(u8),Bold,Italic,Code,Quote}
#[derive(Debug,PartialEq,Eq)]
pub struct Span{pub start:usize,pub end:usize,pub style:Style}
pub struct Preview{pub text:String,pub spans:Vec<Span>,offset:usize}
impl Preview{
    fn push(&mut self,s:&str,style:Option<Style>){
        let start=self.offset;self.offset+=s.encode_utf16().count();self.text.push_str(s);
        if let Some(style)=style{if start<self.offset&&self.spans.len()<12000{self.spans.push(Span{start,end:self.offset,style});}}
    }
    fn inline(&mut self,mut text:&str,base:Option<Style>){
        // Only matching same-line delimiters are interpreted. No recursive parsing.
        while !text.is_empty(){
            let token=[("**",Style::Bold),("__",Style::Bold),("*",Style::Italic),("_",Style::Italic),("\x60",Style::Code)].into_iter()
                .filter(|(marker,_)|text.starts_with(marker))
                .find_map(|(marker,style)|{let after=&text[marker.len()..];let end=after.find(marker)?;if end==0{return None;}Some((marker,style,end))});
            if let Some((marker,style,end))=token{
                self.push(&text[marker.len()..marker.len()+end],Some(style));text=&text[marker.len()*2+end..];
            }else{
                // Copy a run, rather than allocating a span per character.
                let mut n=text.chars().next().unwrap().len_utf8();
                for(c,_)in text[n..].char_indices().filter(|(_,c)|matches!(c,'*'|'_'|'\x60')).take(1){n+=c;break;}
                if !text[n..].starts_with(['*','_','\x60']){n=text.len();}
                self.push(&text[..n],base);text=&text[n..];
            }
        }
    }
}
pub fn render(source:&str)->Option<Preview>{
    if source.len()>1_048_576{return None;}
    let mut out=Preview{text:String::with_capacity(source.len()),spans:Vec::new(),offset:0};
    let normalized=source.replace("\r\n","\n").replace('\r',"\n");let mut code=false;
    for (i,line) in normalized.split('\n').enumerate(){
        if i>0{out.push("\r",None);}
        if line.starts_with("\x60\x60\x60"){code=!code;out.push(line,Some(Style::Code));continue;}
        if code{out.push(line,Some(Style::Code));continue;}
        let hashes=line.bytes().take_while(|&b|b==b'#').count();
        if (1..=6).contains(&hashes)&&line.as_bytes().get(hashes)==Some(&b' '){out.push(&line[hashes+1..],Some(Style::Heading(hashes as u8)));continue;}
        if let Some(t)=line.strip_prefix("> "){out.push("│ ",Some(Style::Quote));out.inline(t,Some(Style::Quote));}
        else if let Some(t)=line.strip_prefix("- ").or_else(||line.strip_prefix("* ")){out.push("• ",None);out.inline(t,None);}
        else{out.inline(line,None);}
    }
    Some(out)
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn preview_keeps_unicode_and_literals(){
        let p=render("# 😀 heading\r\n**bold** and *italic*\n- item\n<script>\n\x60code\x60").unwrap();
        assert_eq!(p.text,"😀 heading\rbold and italic\r• item\r<script>\rcode");
        assert_eq!(p.spans[0],Span{start:0,end:10,style:Style::Heading(1)});
        assert!(p.spans.iter().any(|s|s.style==Style::Bold));
        assert_eq!(render("unclosed *marker").unwrap().text,"unclosed *marker");
    }
}
