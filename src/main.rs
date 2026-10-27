use neurocore_lab::demo_network;
use std::io::{self, BufWriter, Write};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut output = BufWriter::new(io::stdout().lock());
    if args == ["--help"] || args == ["-h"] {
        writeln!(output, "NeuroCore Lab v0.1.0\nUsage: neurocore-lab [--ticks N]\nN: 1..=1000000 (default 20). Writes deterministic JSONL to stdout.")?;
        output.flush()?;
        return Ok(());
    }
    if args == ["--version"] {
        writeln!(output, "neurocore-lab {}", env!("CARGO_PKG_VERSION"))?;
        output.flush()?;
        return Ok(());
    }
    let ticks: u64 = match args.as_slice() {
        [] => 20,
        [flag, count] if flag == "--ticks" => count.parse()?,
        _ => return Err("usage: neurocore-lab [--ticks N] (or --help / --version)".into()),
    };
    if !(1..=1_000_000).contains(&ticks) {
        return Err("ticks must be in 1..=1000000".into());
    }
    let mut network = demo_network()?;
    writeln!(output, "{{\"schema_version\":1,\"model\":\"neurocore-lab-0.1.0-demo\",\"ticks\":{ticks},\"arithmetic\":\"integer-v1\"}}")?;
    let mut total_spikes = 0_usize;
    for tick in 0..ticks {
        if tick % 6 == 0 {
            network.inject(tick, 0, 1200)?;
        }
        let result = network.step()?;
        total_spikes += result.spikes.len();
        writeln!(
            output,
            "{{\"tick\":{},\"spikes\":{:?},\"voltages\":{:?},\"pending_events\":{}}}",
            result.tick, result.spikes, result.voltages, result.pending_events
        )?;
    }
    writeln!(
        output,
        "{{\"completed_ticks\":{ticks},\"total_spikes\":{total_spikes},\"pending_events\":{}}}",
        network.pending_events()
    )?;
    output.flush()?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("neurocore-lab: {error}");
        std::process::exit(1);
    }
}
