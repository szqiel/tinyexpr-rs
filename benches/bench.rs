use criterion::{black_box, criterion_group, criterion_main, Criterion};
use tinyexpr_rs::{compile, eval, interp, TeBinding, TeVariable};

fn bench_interp_unparsed(c: &mut Criterion) {
    let mut group = c.benchmark_group("interp_unparsed");

    group.bench_function("5+10", |b| {
        b.iter(|| {
            black_box(interp(black_box("5+10"), None));
        })
    });

    group.bench_function("pythagoras_assign", |b| {
        b.iter(|| {
            black_box(interp(black_box("sqrt(3^2 + 4^2)"), None));
        })
    });

    group.bench_function("rational_multi_term", |b| {
        b.iter(|| {
            black_box(interp(black_box("(1/(1+1)+2/(1+2)+3/(1+3))"), None));
        })
    });

    group.finish();
}

fn bench_eval_compiled(c: &mut Criterion) {
    let mut group = c.benchmark_group("eval_compiled");
    let a_val = 5.0;
    let vars = [TeVariable {
        name: "a",
        binding: TeBinding::Ref(&a_val),
    }];

    let exprs = [
        ("a+5", "a+5"),
        ("5+a+5", "5+a+5"),
        ("abs(a+5)", "abs(a+5)"),
        ("sqrt(a^1.5+a^2.5)", "sqrt(a^1.5+a^2.5)"),
        ("a+(5*2)", "a+(5*2)"),
        ("(a+5)*2", "(a+5)*2"),
        ("rational_multi_term", "(1/(a+1)+2/(a+2)+3/(a+3))"),
    ];

    for (name, expr_str) in exprs {
        let ast = compile(expr_str, &vars).expect("Failed to compile benchmark expression");
        group.bench_function(name, |b| {
            b.iter(|| {
                black_box(eval(black_box(&ast)));
            })
        });
    }

    group.finish();
}

fn bench_interp_complex(c: &mut Criterion) {
    let mut group = c.benchmark_group("interp_complex");
    let a_val = 2.5;
    let vars = [TeVariable {
        name: "a",
        binding: TeBinding::Ref(&a_val),
    }];

    let trig_ast = compile("sin(a)^2 + cos(a)^2", &vars).unwrap();
    group.bench_function("eval_trig_identity", |b| {
        b.iter(|| {
            black_box(eval(black_box(&trig_ast)));
        })
    });

    let log_exp_ast = compile("ln(a+1) + log10(a+2) + exp(a/10)", &vars).unwrap();
    group.bench_function("eval_log_exp_multi_term", |b| {
        b.iter(|| {
            black_box(eval(black_box(&log_exp_ast)));
        })
    });

    let rational_ast = compile("(1/(a+1)+2/(a+2)+3/(a+3))", &vars).unwrap();
    group.bench_function("eval_rational_multi_term", |b| {
        b.iter(|| {
            black_box(eval(black_box(&rational_ast)));
        })
    });

    group.bench_function("unparsed_trig_identity", |b| {
        b.iter(|| {
            black_box(interp(black_box("sin(1.5)^2 + cos(1.5)^2"), None));
        })
    });

    group.bench_function("unparsed_log_exp_multi_term", |b| {
        b.iter(|| {
            black_box(interp(
                black_box("ln(2.5+1) + log10(2.5+2) + exp(2.5/10)"),
                None,
            ));
        })
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_interp_unparsed,
    bench_eval_compiled,
    bench_interp_complex
);
criterion_main!(benches);
