//! RichEdit internally represents each paragraph break with one UTF-16 CR.
//! ZenPad's document, search and recovery APIs use CRLF UTF-16 offsets.
pub fn to_document(native:&[u16],offset:usize)->usize{
    let end=offset.min(native.len());
    end+native[..end].iter().filter(|&&c|c==13).count()
}
pub fn to_native(native:&[u16],offset:usize)->usize{
    let mut document=0usize;
    for (index,&c) in native.iter().enumerate(){
        if document>=offset{return index;}
        document+=if c==13{2}else{1};
        if document>offset{return index;}
    }
    native.len()
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn crlf_and_surrogates(){
        let native:Vec<u16>="😀\rabc\r".encode_utf16().collect();
        for i in 0..=native.len(){assert_eq!(to_native(&native,to_document(&native,i)),i);}
        assert_eq!(to_document(&native,3),4);
        assert_eq!(to_native(&native,4),3);
        assert_eq!(to_native(&native,3),2);
        assert_eq!(to_native(&native,usize::MAX),native.len());
    }
}
