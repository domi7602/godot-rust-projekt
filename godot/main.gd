extends Node2D


func _ready() -> void:
	print("GDScript: Scene gestartet")
	var greeter := Greeter.new()
	add_child(greeter)
	greeter.hello()
