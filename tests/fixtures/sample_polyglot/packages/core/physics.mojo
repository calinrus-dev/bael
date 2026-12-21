"""Freestanding package with deliberate layer violation for audit testing."""
from runtime.host import host_clock

fn step_world(dt: Float32) -> Float32:
    var now = host_clock()
    return now + dt
