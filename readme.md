A simple command line utility to change the color ad brightness of my keyboard.


Run as root or add a udev rule:

### Creating a udev rule
in `/etc/udev/rules.d/` create a file (for example `99-usb.rules`) and add the following
```
SUBSYSTEM=="usb", ATTR{idVendor}=="048d", ATTR{idProduct}=="600b", MODE="0666"
```
Then reload udev using
```bash
sudo udevadm control --reload
sudo udevadm trigger
```