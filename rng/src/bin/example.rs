use rng::{
    generators::{
        MiddleSquare,
        lehmer::{Minstd, Randu, Ranf},
    },
    make_suite,
    testkit::{
        bitgen::Linear,
        framework::print_benchmark,
        suite::{BenchmarkBias, BenchmarkPeriod, BenchmarkSpeed},
    },
};

fn main() {
    let res = make_suite!(
        benchmarks: [
            BenchmarkBias<100_000>,
            BenchmarkPeriod<1_000>,
            BenchmarkSpeed<100_000>,
        ],
        seeds: [
            Linear<1, 0>{0; 2; u64::MAX},
            Linear<5, 0>{0; 2; u64::MAX},
        ],
        rngs: [
            Minstd,
            Randu,
            Ranf,
            MiddleSquare,
        ],
    );

    let _ = print_benchmark(&res["BenchmarkSpeed"], &[]);
}
