//! Geometry for the vertical scrollbar, independent of the Win32 UI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollModel {
    pub lines: i32,
    pub page: i32,
    pub first: i32,
}

impl ScrollModel {
    pub fn max_first(self) -> i32 {
        self.lines.saturating_sub(self.page.max(1)).max(self.first).max(0)
    }

    pub fn thumb(self, track: i32, minimum: i32) -> Option<(i32, i32)> {
        if track <= 0 || self.max_first() == 0 {
            return None;
        }
        let proportional = (i64::from(track) * i64::from(self.page.max(1))
            / i64::from(self.lines.max(1))) as i32;
        let length = proportional.clamp(minimum.clamp(1, track), track);
        let travel = track - length;
        let position = (i64::from(travel) * i64::from(self.first.clamp(0, self.max_first()))
            / i64::from(self.max_first())) as i32;
        Some((position, length))
    }

    pub fn line_at(self, pixel: i32, track: i32, minimum: i32) -> i32 {
        let Some((_, length)) = self.thumb(track, minimum) else { return 0 };
        let travel = track - length;
        if travel <= 0 { return self.first; }
        ((i64::from(pixel.clamp(0, travel)) * i64::from(self.max_first())
            + i64::from(travel / 2)) / i64::from(travel)) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_when_content_fits() {
        assert_eq!(ScrollModel { lines: 3, page: 30, first: 0 }.thumb(100, 24), None);
    }

    #[test]
    fn reaches_both_ends() {
        let s = ScrollModel { lines: 100, page: 20, first: 80 };
        assert_eq!(s.thumb(200, 24), Some((160, 40)));
        assert_eq!(s.line_at(-50, 200, 24), 0);
        assert_eq!(s.line_at(500, 200, 24), 80);
    }

    #[test]
    fn remains_bounded_for_large_files() {
        let s = ScrollModel { lines: 10_000_000, page: 30, first: 5_000_000 };
        let (start, length) = s.thumb(900, 28).unwrap();
        assert_eq!(length, 28);
        assert!((0..=872).contains(&start));
        assert_eq!(s.line_at(872, 900, 28), 9_999_970);
    }

    #[test]
    fn handles_tiny_track_and_native_overscroll() {
        let s = ScrollModel { lines: 10, page: 5, first: 8 };
        assert_eq!(s.max_first(), 8);
        assert_eq!(s.thumb(4, 24), Some((0, 4)));
        assert_eq!(s.line_at(2, 4, 24), 8);
        assert_eq!(s.thumb(0, 24), None);
    }
}

 /// Accumulate sub-detent precision wheel input without losing signed deltas.
 #[derive(Clone,Copy,Debug,Default)]
 pub struct WheelAccumulator { remainder:i32 }
 impl WheelAccumulator {
     pub const fn new()->Self{Self{remainder:0}}
     pub fn push(&mut self,delta:i32)->i32{
         let total=self.remainder.saturating_add(delta);
         self.remainder=total%120;
         total/120
     }
 }
 #[cfg(test)]
 #[test]
 fn wheel_precision_and_direction(){
     let mut w=WheelAccumulator::new();
     assert_eq!(w.push(-30),0);
     assert_eq!(w.push(-90),-1);
     assert_eq!(w.push(240),2);
     assert_eq!(w.push(60),0);
     assert_eq!(w.push(-60),0);
     assert_eq!(w.push(120),1);
 }

#[derive(Clone,Copy,Debug,Default)]
pub struct TabViewport{pub total:usize,pub visible:usize,pub offset:usize}
impl TabViewport{
    fn max_offset(self)->usize{self.total.saturating_sub(self.visible.max(1))}
    pub fn scroll(&mut self,delta:i32){
        self.offset=self.offset.min(self.max_offset());
        self.offset=if delta<0{self.offset.saturating_sub(delta.unsigned_abs()as usize)}else{self.offset.saturating_add(delta as usize).min(self.max_offset())};
    }
    pub fn reveal(&mut self,active:usize){
        self.offset=self.offset.min(self.max_offset());
        if active>=self.total{return;}
        if active<self.offset{self.offset=active;}
        else if active>=self.offset.saturating_add(self.visible.max(1)){self.offset=active+1-self.visible.max(1);}
    }
}
#[cfg(test)]
#[test]
fn tab_browsing_and_selection_are_independent(){
    let mut t=TabViewport{total:25,visible:6,offset:0};
    t.scroll(3);assert_eq!(t.offset,3);
    t.scroll(100);assert_eq!(t.offset,19);
    t.reveal(0);assert_eq!(t.offset,0);
    t.reveal(24);assert_eq!(t.offset,19);
    t.visible=30;t.scroll(-1);assert_eq!(t.offset,0);
}

/** Convert a drop boundary (before a tab or after the final tab) to an index
 * after removing the source tab. Invalid inputs are rejected. */
pub fn tab_destination(total:usize,source:usize,boundary:usize)->Option<usize>{
    if source>=total||boundary>total{return None;}
    Some(if boundary>source{boundary-1}else{boundary})
}
#[cfg(test)]
#[test]
fn tab_drop_boundaries(){
    assert_eq!(tab_destination(5,0,5),Some(4));
    assert_eq!(tab_destination(5,4,0),Some(0));
    assert_eq!(tab_destination(5,2,2),Some(2));
    assert_eq!(tab_destination(5,2,3),Some(2));
    assert_eq!(tab_destination(5,1,4),Some(3));
    assert_eq!(tab_destination(0,0,0),None);
    assert_eq!(tab_destination(5,1,6),None);
}
