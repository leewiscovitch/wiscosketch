// No console window on Windows in a release build
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sketch_spike_lib::run()
}
