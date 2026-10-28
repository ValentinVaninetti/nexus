use telar::house::{Room, ROOMS};
use telar::world::World;

fn main() -> anyhow::Result<()> {
    println!("agent injection test");
    // Simulate
    let mut world = World::new(7);
    for _ in 0..100 {
        let _seen = world.seen_from(Room::Hall);
        world.step();
    }
    println!("ok");
    Ok(())
}
