use bevy::prelude::*;

#[derive(Component)]
pub struct Item;

#[derive(Component)]
pub struct Inventory {
    items: Vec<Entity>,
    max_capacity: usize,
}

impl Inventory {
    pub fn with_capacity(max_capacity: usize) -> Self {
        Self {
            items: Vec::new(),
            max_capacity,
        }
    }

    pub fn items(&self) -> &[Entity] {
        &self.items
    }

    pub fn max_capacity(&self) -> usize {
        self.max_capacity
    }

    pub fn try_add(&mut self, item: Entity) -> Result<(), Entity> {
        if self.items.len() >= self.max_capacity {
            return Err(item);
        }

        self.items.push(item);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_add_rejects_items_when_at_capacity() {
        let mut world = World::new();
        let first = world.spawn_empty().id();
        let second = world.spawn_empty().id();
        let mut inventory = Inventory::with_capacity(1);

        assert_eq!(inventory.try_add(first), Ok(()));
        assert_eq!(inventory.try_add(second), Err(second));
        assert_eq!(inventory.items(), &[first]);
    }
}
