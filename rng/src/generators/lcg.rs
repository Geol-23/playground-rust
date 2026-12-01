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
        (self.state & P::MASK) as u32 >> P::SHIFT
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

impl<P: LcgParams> SeedableRNG<u64> for Lcg<P> {
    fn new(seed: Seed<u64>) -> Self {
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
    ( $name:ident/$pname:ident: ($m:expr, $a:expr, $c:expr, $rh:expr=>$rl:expr) ) => {
        #[derive(Debug, Clone, Copy)]
        pub struct $pname;
        impl LcgParams for $pname {
            const M: u64 = { $m };
            const A: u64 = { $a };
            const C: u64 = { $c };
            const MASK: u64 = { (1u64 << $rh + 1) - 1 };
            const SHIFT: u32 = { $rl };
        }
        #[deprecated(note="Example only. Do not use.")]
        pub type $name = Lcg<$pname>;
    };
    ( $name:ident/$pname:ident: ($m:expr, $a:expr, $c:expr) ) => {
        #[derive(Debug, Clone, Copy)]
        pub struct $pname;
        impl LcgParams for $pname {
            const M: u64 = { $m };
            const A: u64 = { $a };
            const C: u64 = { $c };
            const MASK: u64 = u64::MAX;
            const SHIFT: u32 = 0u32;
        }
        #[deprecated(note="Example only. Do not use.")]
        pub type $name = Lcg<$pname>;
    };
}

make_lcg! {
    // ZX81, ZX Spectrum: doesn't use a simple mask and shift
    {Ranqd1/Ranqd1Params:           (2u64.pow(32), 1664525,     1013904223          )},
    {Borland/BorlandParams:         (2u64.pow(31), 22695477,    1,          30=>16  )},
    {LBorland/LBorlandParams:       (2u64.pow(31), 22695477,    1,          30=>0   )},
    {Glibc/GlibcParams:             (2u64.pow(31), 1103515245,  12345,      30=>0   )},
    {C17/C17Params:                 (2u64.pow(31), 1103515245,  12345,      30=>16  )},
    // Virtual Pascal: doesn't use a simple mask and shift
    {TurboPascal/TurboPascalParams: (2u64.pow(32), 134775813,   1                   )},
    {Msvc/MsvcParams:               (2u64.pow(31), 214013,      2531011,    30=>16  )},
    {VisualBasic/VisualBasicParams: (2u64.pow(24), 1140671485,  12820163            )},
    // minstd_rand0: see lehmer.rs
    {OpenVMS/OpenVMSParams:         (2u64.pow(32), 69069,       1                   )},
    // Random0: doesn't use a simple mask and shift
}
