use crate::core::{RandomNumberGenerator, Seed, SeedableRNG, StatefulRNG};

pub trait LcgParams {
    const M: u64;
    const A: u64;
    const C: u64;
    const MASK: u64;
    const SHIFT: u32;
}

#[derive(Debug, Clone, Copy)]
pub struct Lcg<P: LcgParams> {
    state: u64,
    _p: core::marker::PhantomData<P>,
}

impl<P: LcgParams> Lcg<P> {
    const VALID: () = {
        assert!(0 < P::M, "0 < M");
        assert!(0 < P::A && P::A < P::M, "0 < A < M");
        assert!(0 <= P::C && P::C < P::M, "0 <= C < M");
    };
}

impl<P: LcgParams> RandomNumberGenerator for Lcg<P> {
    type Bits = u32;

    fn next(self: &mut Self) -> Self::Bits {
        self.state = (P::A * self.state + P::C) % P::M;
        self.state as u32
    }
}

impl<P: LcgParams> SeedableRNG<u32> for Lcg<P> {
    fn new(seed: Seed<u32>) -> Self {
        let () = Self::VALID;
        let val = seed.val();
        if !(0 <= val && (val as u64) < P::M) {
            panic!("!(0 <= seed && seed < M)")
        }
        return Self {
            state: val as u64,
            _p: std::marker::PhantomData,
        };
    }
}

impl<P: LcgParams + Clone> StatefulRNG for Lcg<P> {
    fn state_eq(self: &Self, other: &Self) -> bool {
        self.state == other.state
    }

    fn state_set(self: &mut Self, other: &Self) {
        self.state = other.state
    }
}

#[macro_export]
macro_rules! make_lcg {
    ( $({ $($tt:tt)* }),+ $(,)? ) => {
        $(make_lcg!( $($tt)* );)+
    };
    ( $name:ident/$pname:ident: ($m:expr, $a:expr, $c:expr, $mask:expr, $shift:expr) ) => {
        struct $pname;
        impl LcgParams for $pname {
            const M: u64 = { $m };
            const A: u64 = { $a };
            const C: u64 = { $c };
            const MASK: u64 = { $mask };
            const SHIFT: u32 = { $shift };
        }
        pub type $name = Lcg<$pname>;
    };
    ( $name:ident/$pname:ident: ($m:expr, $a:expr, $c:expr) ) => {
        pub struct $pname;
        impl LcgParams for $pname {
            const M: u64 = { $m };
            const A: u64 = { $a };
            const C: u64 = { $c };
            const MASK: u64 = u64::MAX;
            const SHIFT: u32 = 0u32;
        }
        pub type $name = Lcg<$pname>;
    };
}

make_lcg! {
    {Ranqd1/Ranqd1Params: (2u64.pow(32), 1664525, 1013904223)},
}
