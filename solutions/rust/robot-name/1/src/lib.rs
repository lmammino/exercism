use rand::{Rng, RngExt};
use std::{cell::RefCell, collections::HashSet, rc::Rc};

/// Set of names currently in use, shared between a factory and its robots.
type UsedNames = Rc<RefCell<HashSet<String>>>;

/// A `RobotFactory` is responsible for ensuring that all robots produced by
/// it have a unique name. Robots from different factories can have the same
/// name.
pub struct RobotFactory {
    used: UsedNames,
}

pub struct Robot {
    name: String,
    used: UsedNames,
}

fn random_name<R: Rng>(rng: &mut R) -> String {
    format!(
        "{}{}{:03}",
        rng.random_range(b'A'..=b'Z') as char,
        rng.random_range(b'A'..=b'Z') as char,
        rng.random_range(0..1000)
    )
}

/// Generates random names until one is found that isn't in use, then marks it as used.
fn generate_unique<R: Rng>(used: &RefCell<HashSet<String>>, rng: &mut R) -> String {
    let mut used = used.borrow_mut();
    loop {
        let name = random_name(rng);
        if used.insert(name.clone()) {
            return name;
        }
    }
}

impl RobotFactory {
    pub fn new() -> Self {
        Self {
            used: Rc::new(RefCell::new(HashSet::new())),
        }
    }

    pub fn new_robot<R: Rng>(&mut self, rng: &mut R) -> Robot {
        let name = generate_unique(&self.used, rng);
        Robot {
            name,
            used: Rc::clone(&self.used),
        }
    }
}

impl Robot {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn reset<R: Rng>(&mut self, rng: &mut R) {
        // Generate the new name before releasing the old one,
        // so the robot is guaranteed to get a different name.
        let new_name = generate_unique(&self.used, rng);
        self.used.borrow_mut().remove(&self.name);
        self.name = new_name;
    }
}

impl Drop for Robot {
    // A destroyed robot releases its name so it can be reused.
    fn drop(&mut self) {
        self.used.borrow_mut().remove(&self.name);
    }
}
