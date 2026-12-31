use bevy::prelude::*;

#[derive(Component)]
pub struct Item;

#[derive(Component)]
pub struct Inventory {
    items: Vec<Option<Entity>>,
}

impl Inventory {
    pub fn with_capacity(max_capacity: usize) -> Self {
        Self {
            items: vec![None; max_capacity],
        }
    }

    pub fn items(&self) -> &[Option<Entity>] {
        &self.items
    }

    pub fn max_capacity(&self) -> usize {
        self.items.len()
    }

    pub fn try_add(&mut self, slot: usize, item: Entity) -> Result<(), Entity> {
        let Some(target) = self.items.get_mut(slot) else {
            return Err(item);
        };
        if target.is_some() {
            return Err(item);
        }

        *target = Some(item);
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

        assert_eq!(inventory.try_add(0, first), Ok(()));
        assert_eq!(inventory.try_add(0, second), Err(second));
        assert_eq!(inventory.items(), &[Some(first)]);
    }
}
