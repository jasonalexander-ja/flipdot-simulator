# MQTT Flipdot Simulator

Listens for MQTT messages on a local broker and shows a command line art representation of Nottingham Hackspaces [Flipdot Display](https://wiki.nottinghack.org.uk/wiki/Flipdot). 

Currently only responds to `nh/flipdot/comfy/raw`. 

## Running 

Ensure you have a [Mosquitto MQTT](https://mosquitto.org/download/) broker running and have the [Rust](https://rust-lang.org/tools/install/) toolchain installed. 

In a command line navigate to the root of this project and run `cargo run` and you should be good to go. 
