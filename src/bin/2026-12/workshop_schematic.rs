use crate::{RoomDefinition, RoomName, Workshop};
use std::collections::HashMap;
use std::collections::hash_map::Entry;

#[derive(Default, Debug)]
pub struct WorkshopSchematic {
    rooms: HashMap<RoomName, RoomDefinition>,
    size: usize,
}

impl WorkshopSchematic {
    pub fn new() -> Self {
        WorkshopSchematic::default()
    }

    pub fn add_room(
        &mut self,
        name: RoomName,
        definition: RoomDefinition,
    ) -> Result<(), RoomDefinition> {
        if self.rooms.is_empty() {
            self.size = definition.size();
        }

        if let Entry::Vacant(e) = self.rooms.entry(name)
            && self.size == definition.size()
        {
            e.insert(definition);
            Ok(())
        } else {
            Err(definition)
        }
    }

    pub fn room(&self, name: RoomName) -> Option<&RoomDefinition> {
        self.rooms.get(&name)
    }

    pub fn deploy_workshop(&self, instance: RoomName, expansions: u32) -> Option<Workshop> {
        Workshop::deploy(self, instance, expansions)
    }
}
