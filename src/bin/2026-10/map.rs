use crate::Region;

pub struct Map(pub Box<[Region]>);

impl Map {
    pub fn product_of_numbers_of_shelter_instructions(&self) -> usize {
        self.0
            .iter()
            .map(Region::number_of_shelter_instructions)
            .product()
    }

    pub fn product_of_numbers_of_broadcast_shelter_instructions(&self) -> usize {
        self.0
            .iter()
            .map(Region::number_of_broadcast_instructions)
            .product()
    }
}
