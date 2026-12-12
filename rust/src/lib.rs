use godot::prelude::*;
use godot::classes::Node2D;

struct GodotRustStarter;

#[gdextension]
unsafe impl ExtensionLibrary for GodotRustStarter {}

#[derive(GodotClass)]
#[class(base=Node2D, init)]
struct Greeter {
	base: Base<Node2D>,
}

#[godot_api]
impl Greeter {
	#[func]
	fn hello(&self) {
		print!("Hallo aus Rust (gdext 0.5)!\n");
	}
}
