use crate::generators::lcg::{Lcg, LcgParams};
use crate::make_lcg;

macro_rules! make_lehmer {
    ( $( $name:ident/$pname:ident: ($a:expr, $m:expr) ),+ $(,)? ) => {
        $(
            make_lcg!($name/$pname: ($m, $a, 0));
        )+
    };
}

make_lehmer!(
    Minstd/MinstdParams: (7u64.pow(5), (1u64 << 31) - 1),
    Zx81/Zx81Params: (75, 2u64.pow(16) + 1),
    Ranf/RanfParams: (44_485_709_377_909, 2u64.pow(48)),
    Randu/RanduParams: (65_539, 2u64.pow(31)),
);
