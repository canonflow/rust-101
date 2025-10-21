pub struct Coordinate {
    pub x: f64,
    pub y: f64,
}

// * Implement our functions to structs that we define
impl Coordinate {
    pub fn add(self, coord: Coordinate) -> Coordinate {
        let new_x = self.x + coord.x;
        let new_y = self.y + coord.y;

        Coordinate { x: new_x, y: new_y }
    }
}

fn main(){}