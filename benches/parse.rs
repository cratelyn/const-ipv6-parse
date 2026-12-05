use {
    arbitrary::{Arbitrary, Unstructured},
    const_ipv6_parse::try_parse,
    criterion::{BenchmarkId, Criterion, criterion_group, criterion_main},
    std::{fmt::Display, hint::black_box, net::Ipv6Addr},
};

criterion_main!(benches);

criterion_group!(
    benches,
    const_ipv6_parse_parses_random_addresses,
    std_parses_random_addresses
);

fn const_ipv6_parse_parses_random_addresses(crit: &mut Criterion) {
    _parses_random_addresses(crit, "const_ipv6_parse", try_parse);
}

fn std_parses_random_addresses(crit: &mut Criterion) {
    _parses_random_addresses(crit, "std", |s| s.parse::<Ipv6Addr>());
}

fn _parses_random_addresses<F, E>(crit: &mut Criterion, func_name: &'static str, func: F)
where
    F: Fn(&str) -> Result<Ipv6Addr, E> + Copy,
    E: std::error::Error,
{
    // Generates an arbitrary Ipv6Addr.
    let gen_ip = || {
        let mut segments = [0_u8; 16];
        getrandom::fill(&mut segments).unwrap();
        let mut unstructured = Unstructured::new(&segments);
        let ip = Ipv6Addr::arbitrary(&mut unstructured).unwrap();
        ip.to_string()
    };

    // Generate 8 arbitrary addresses.
    let inputs = std::iter::repeat_with(gen_ip).take(8);

    let mut group = crit.benchmark_group("parse_random");
    for ip in inputs {
        let name = BenchmarkName {
            func_name,
            ip: ip.clone(),
        };
        let id = BenchmarkId::from_parameter(name);
        group.bench_with_input(id, ip.as_str(), |bencher, input| {
            let routine = move || black_box(func(input));
            bencher.iter(routine)
        });
    }
}

struct BenchmarkName {
    func_name: &'static str,
    ip: String,
}

impl Display for BenchmarkName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { func_name, ip } = self;
        f.write_fmt(format_args!("{}-{}", func_name, ip))
    }
}
