use std::time::Duration;

use clap::Parser;
use rusb::{ConfigDescriptor, DeviceHandle, GlobalContext};

const VID: u16 = 0x048d;
const PID: u16 = 0x600b;

pub const BRIGHTNESS: &[u8] = &[0x00, 0x08, 0x16, 0x24, 0x32];

pub const COLORS: &[(&str, u32)] = &[
    ("white", 0xFFFFFFFF),
    ("red", 0xFFFF0000),
    ("green", 0xFF00FF00),
    ("blue", 0xFF0000FF),
    ("yellow", 0xFFFFFF00),
    ("cyan", 0xFF00FFFF),
    ("magenta", 0xFFFF00FF),
];

#[derive(Parser, Debug)]
#[command(version, about, long_about = None, arg_required_else_help = true)]
struct Args {
    /// Can be a predefined color or a hex code
    #[arg(short, long)]
    color: Option<String>,

    /// Brightness level (0-4) 0 being off
    #[arg(short, long)]
    brightness: Option<u8>,

    /// Lists all predefined colors
    #[arg(long)]
    list: bool,
}

struct ControlCenter {
    handle: DeviceHandle<GlobalContext>,
    iface: u8,
    endpoint_out: u8,
}

impl ControlCenter {
    pub fn open() -> Self {
        let handle = rusb::open_device_with_vid_pid(VID, PID).unwrap();
        let dev = handle.device();
        let cfg = dev.active_config_descriptor().unwrap();
        let (iface, endpoint_out) = get_endpoints(&cfg).unwrap();
        if handle.kernel_driver_active(iface).unwrap() {
            handle.detach_kernel_driver(iface).unwrap();
        }

        handle.claim_interface(iface).unwrap();

        return Self {
            handle,
            iface,
            endpoint_out,
        };
    }

    pub fn adjust_brightness(&self, bightness: u8) {
        let buf: [u8; _] = [0x08, 0x02, 0x33, 0x00, bightness, 0x00, 0x00, 0x00];
        self.handle
            .write_control(0x21, 0x09, 0x300, 1, &buf, Duration::from_secs(1))
            .unwrap();
    }

    pub fn set_color(&self, color: u32) {
        let b = BRIGHTNESS[4];
        self.adjust_brightness(b);
        let buf: [u8; _] = [0x12, 0x00, 0x00, 0x08, 0x01, 0x00, 0x00, 0x00];
        self.handle
            .write_control(0x21, 0x09, 0x300, 1, &buf, Duration::from_secs(1))
            .unwrap();

        let bytes = color.to_be_bytes();

        for _ in 0..128 {
            self.handle
                .write_bulk(self.endpoint_out, &bytes, Duration::from_secs(1))
                .unwrap();
        }
    }
}

impl Drop for ControlCenter {
    fn drop(&mut self) {
        self.handle.release_interface(self.iface).unwrap();
    }
}

pub fn parse_color(input: &str) -> Result<u32, String> {
    let s = input.trim();

    if s.starts_with('#') {
        let hex = s.strip_prefix('#').unwrap_or(s);
        let rgb = u32::from_str_radix(hex, 16).map_err(|_| "invalid color")?;
        return Ok(0xFF000000 | rgb);
    }

    let name = s.to_ascii_lowercase();

    COLORS
        .iter()
        .find_map(|(s, rgb)| if s == &name { Some(*rgb) } else { None })
        .ok_or_else(|| "unknown color".into())
}

fn get_endpoints(cfg: &ConfigDescriptor) -> Option<(u8, u8)> {
    for interface in cfg.interfaces() {
        let num = interface.number();
        for desc in interface.descriptors() {
            for endpoints in desc.endpoint_descriptors() {
                if endpoints.direction() == rusb::Direction::Out {
                    return Some((num, endpoints.address()));
                }
            }
        }
    }
    None
}

fn main() {
    let args = Args::parse();

    if args.list {
        for (color, _) in COLORS {
            println!("{color}");
        }
        return;
    }

    let cc = ControlCenter::open();

    if let Some(color) = args.color {
        let c = match parse_color(&color) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{e}");
                return;
            }
        };
        cc.set_color(c);
    }
    if let Some(level) = args.brightness {
        let level = level.clamp(0, 4) as usize;
        let b = BRIGHTNESS[level];
        cc.adjust_brightness(b);
    }
}
