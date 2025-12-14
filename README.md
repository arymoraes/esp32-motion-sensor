sudo usermod -a -G dialout $USER
sudo chmod 666 /dev/ttyUSB0

Flash command: espflash flash target/xtensa-esp32-espidf/debug/motion-sensor --monitor

Build command: cargo build

maybe i need

[info]: Installation successfully completed!

	To get started, you need to set up some environment variables by running: '. /Users/domlimoso/export-esp.sh'
	This step must be done every time you open a new terminal.
	    See other methods for setting the environment in https://esp-rs.github.io/book/installation/riscv-and-xtensa.html#3-set-up-the-environment-variables
domlimoso@Biancas-MacBook-Air ~ % 

yes definitely need 

source $HOME/export-esp.sh
