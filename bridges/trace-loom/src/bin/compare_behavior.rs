use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    // Compare behavior
    let mut w1 = World::new(123);
    let mut w2 = World::new(123);
    for _ in 0..1000 {
        let _ = w1.seen_from(Room::at(0));
        let _ = w2.seen_from(Room::at(0));
        w1.step();
        w2.step();
    }
    println!("done");
    Ok(())
}
