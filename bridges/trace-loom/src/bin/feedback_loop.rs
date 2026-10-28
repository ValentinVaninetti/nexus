use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("=== Feedback loop ===");
    let mut w = World::new(999);
    for i in 0..1000 {
        let _ = w.seen_from(Room::at(i % ROOMS.len()));
        w.step();
    }
    println!("feedback cycle complete");
    Ok(())
}
