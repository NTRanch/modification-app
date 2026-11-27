//! Headless run: demonstrates torogao-modapp's deterministic core — a fixed two-path day loop over the measured dynamics tables (four Morning nodes, a room move, four Afternoon nodes), printing the step count (8 node plays) and an FNV-1a hash of the final game state. Expected output: one line `steps=8 hash=<16 hex digits>`; running it twice prints identical hashes.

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

/// Fixed workload length, in node plays.
const STEPS: usize = 8;

fn main() {
    match run_once() {
        Ok(hash) => println!("steps={STEPS} hash={hash:016x}"),
        Err(e) => {
            eprintln!("headless_run failed: {e}");
            std::process::exit(1);
        }
    }
}
