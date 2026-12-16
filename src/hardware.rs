#[repr(C)]
pub struct HardwareState {
    pub heading: f32,
    pub x: f32,
    pub y: f32,
    pub claw_open: bool,
    pub intake_dir: bool, // FWD: true REV: false
    pub intake_speed: f32,
    pub lift: f32, // In percent, actual height setting is a constant based on the inverse kinematics setup,
    pub delay_remaining: f32, // In milliseconds   
}