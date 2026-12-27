use orpheus_domain::Randomness;

pub struct SystemRandom;

impl Randomness for SystemRandom {
    fn below(&mut self, bound: usize) -> usize {
        fastrand::usize(..bound)
    }
}
