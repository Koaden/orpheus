pub trait Randomness {
    /// A number in `0..bound`. `bound` is never zero.
    fn below(&mut self, bound: usize) -> usize;
}
