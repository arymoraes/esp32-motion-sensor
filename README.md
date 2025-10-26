sudo usermod -a -G dialout $USER
sudo chmod 666 /dev/ttyUSB0

Flash command: espflash flash target/xtensa-esp32-espidf/debug/motion-sensor --monitor

Build command: cargo build
