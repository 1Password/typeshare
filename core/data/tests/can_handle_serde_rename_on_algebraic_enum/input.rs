#[typeshare]
#[serde(tag = "type", content = "content", rename = "ShapeTwo")]
pub enum Shape {
    Circle { radius: f32 },
    Square(f32),
}
