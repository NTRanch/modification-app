//! Hot-path benchmarks for torogao-modapp (hand-rolled, std::time only, no new dependencies): the fixed two-path day loop (8 node plays over the measured tables), and the determinism twin-run cost.
use std::time::Instant;

/// FNV-1a 64-bit hash: deterministic across runs and platforms.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn run_once() -> Result<u64, Box<dyn std::error::Error>> {
    let dynamics = torogao_modapp::measured_dynamics()?;
    let mut game = torogao_modapp::Game::new(dynamics);
    for node in [
        "BreastExpansion-1",
        "BreastExpansion-2",
        "BreastExpansion-3",
        "BreastExpansion-4",
    ] {
        let outcome = game.play_node(node, true, 1.0)?;
        if !outcome.completed {
            return Err(format!("node {node} did not complete").into());
        }
    }
    game.set_room(4)?;
    for node in ["Bimbo-1", "Bimbo-2", "Bimbo-3", "Bimbo-4"] {
        game.wait();
        let outcome = game.play_node(node, true, 1.0)?;
        if !outcome.completed {
            return Err(format!("node {node} did not complete").into());
        }
    }
    let mut material = Vec::new();
    material.extend_from_slice(&game.day().to_le_bytes());
    material.extend_from_slice(&game.points().to_le_bytes());
    material.extend_from_slice(game.current_node().as_bytes());
    material.extend_from_slice(&(game.seen_nodes().len() as u64).to_le_bytes());
    Ok(fnv1a(&material))
}

/// Day-loop repetitions per timing sample.
const REPS: usize = 201;

fn main() {
    let start = Instant::now();
    let mut checksum: u64 = 0;
    for _ in 0..REPS {
        match run_once() {
            Ok(h) => checksum ^= h,
            Err(e) => {
                eprintln!("bench failed: {e}");
                std::process::exit(1);
            }
        }
    }
    let elapsed = start.elapsed();
    println!(
        "day_loop: {} reps (8 node plays each) in {:?} ({:.1} us/rep, checksum {:016x})",
        REPS,
        elapsed,
        elapsed.as_micros() as f64 / REPS as f64,
        checksum
    );
    let start = Instant::now();
    let twin = (run_once(), run_once());
    let elapsed = start.elapsed();
    match twin {
        (Ok(a), Ok(b)) => println!(
            "twin_run_determinism: 2 day loops in {:?}, hashes_equal={} hash={:016x}",
            elapsed,
            a == b,
            a
        ),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("bench failed: {e}");
            std::process::exit(1);
        }
    }
}
