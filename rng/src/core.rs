use std::default::Default;
use std::time::{SystemTime, UNIX_EPOCH};

pub trait Mixu128 {
    fn mix(entropy: u128) -> Self;
}

fn mix64(t: u128) -> u64 {
    let mut x = (t as u64) ^ ((t >> 64) as u64);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    x
}

macro_rules! impl_mix {
    ($( $t:ty ),+ $(,)?) => {
        $(
            impl Mixu128 for $t {
                fn mix(entropy: u128) -> Self {
                    mix64(entropy) as $t
                }
            }
        )+
    };
}
impl_mix!(i8, u8, i16, u16, i32, u32, i64, u64, i128);

impl Mixu128 for u128 {
    fn mix(entropy: u128) -> Self {
        entropy
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Seed<T>(T);

impl<T> Seed<T>
where
    T: Mixu128,
{
    fn from_time() -> Self {
        Self(T::mix(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0xa9cdedd0d9aa3b7c375aa31160d4f9b1),
        ))
    }
    pub fn val(self: Self) -> T {
        self.0
    }
    pub fn new(other: T) -> Self {
        Self(other)
    }
}
impl<T> Default for Seed<T>
where
    T: Mixu128,
{
    fn default() -> Self {
        Self::from_time()
    }
}

pub struct RandomNumberIterator<R> {
    rng: R,
}
impl<R> Iterator for RandomNumberIterator<R>
where
    R: RandomNumberGenerator,
{
    type Item = R::Bits;
    fn next(&mut self) -> Option<Self::Item> {
        Some(RandomNumberGenerator::next(&mut self.rng))
    }
}

pub trait RandomNumberGenerator: Sized {
    type Bits;

    fn next(self: &mut Self) -> Self::Bits;
    fn iter_mut(self: &mut Self) -> RandomNumberIterator<&mut Self>
    where
        Self: Sized,
    {
        RandomNumberIterator { rng: self }
    }
}

pub trait SeedableRNG: Sized {
    type SeedVal: Mixu128;

    fn new(seed: Seed<Self::SeedVal>) -> Self;
    fn from_time() -> Self {
        Self::new(Seed::<Self::SeedVal>::from_time())
    }
}

impl<R: RandomNumberGenerator + Sized> RandomNumberGenerator for &mut R {
    type Bits = R::Bits;

    fn next(self: &mut Self) -> R::Bits {
        (**self).next()
    }
}

pub trait StatefulRNG: Sized + Clone {
    fn state_set(self: &mut Self, other: &Self);
    fn state_eq(self: &Self, other: &Self) -> bool;
}
