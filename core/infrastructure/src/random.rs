use orpheus_domain::Randomness;

pub struct SystemRandomness;

impl Randomness for SystemRandomness {
    fn below(&mut self, bound: usize) -> usize {
        fastrand::usize(..bound)
    }
}
