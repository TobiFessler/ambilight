//! Display information tool
//!
//! Lists all connected displays with their identifiers

use ambilight_rust::display_monitor::get_display_name;
use core_graphics::display::CGDisplay;

fn main() {
    println!("=== Display Information Tool ===\n");

    match CGDisplay::active_displays() {
        Ok(displays) => {
            println!("Found {} display(s)\n", displays.len());

            for (i, &display_id) in displays.iter().enumerate() {
                let display = CGDisplay::new(display_id);
                let is_main = display_id == CGDisplay::main().id;
                let name = get_display_name(display_id)
                    .unwrap_or_else(|| format!("Display {}", display_id));

                println!("Display {} {}:", i, if is_main { "(MAIN)" } else { "" });
                println!("  Name:           {}", name);
                println!("  Display ID:     {}", display_id);
                println!(
                    "  Resolution:     {}x{}",
                    display.pixels_wide(),
                    display.pixels_high()
                );
                println!("  Vendor Number:  {}", display.vendor_number());
                println!("  Model Number:   {}", display.model_number());
                println!("  Serial Number:  {}", display.serial_number());
                println!();
            }

            println!("Add these values to your config.toml [display] section to monitor a specific display.");
        }
        Err(e) => {
            eprintln!("Error: Could not get active displays: {:?}", e);
            std::process::exit(1);
        }
    }
}
