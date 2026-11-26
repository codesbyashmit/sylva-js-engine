#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span{
    pub start:usize, 
    pub end:usize,
}
impl Span{ 
    pub fn new(start: usize, end: usize) -> Self {
        Span { start, end }
    }
    pub fn merge (self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

