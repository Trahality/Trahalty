\
    //! Diagnostic discovery for the IO by Red Square Graphite 2 FE 2.4 GHz receiver.
    //! This module deliberately does not decode a battery percentage yet.
    use anyhow::{Context, Result};
    use hidapi::HidApi;

    pub const VID: u16 = 0x10D6;
    pub const PID: u16 = 0x4801;

    #[derive(Debug, Clone)]
    pub struct HidInterface {
        pub usage_page: u16,
        pub usage: u16,
        pub interface_number: i32,
        pub product: String,
        pub manufacturer: String,
    }

    pub fn enumerate() -> Result<Vec<HidInterface>> {
        let api = HidApi::new().context("failed initializing HID API")?;
        Ok(api.device_list()
            .filter(|d| d.vendor_id() == VID && d.product_id() == PID)
            .map(|d| HidInterface {
                usage_page: d.usage_page(),
                usage: d.usage(),
                interface_number: d.interface_number(),
                product: d.product_string().unwrap_or_default().to_string(),
                manufacturer: d.manufacturer_string().unwrap_or_default().to_string(),
            })
            .collect())
    }

    pub fn status() -> String {
        match enumerate() {
            Ok(items) if items.is_empty() => "IO Graphite 2 FE: приёмник не найден".into(),
            Ok(items) => format!(
                "IO Graphite 2 FE: HID найден ({} интерф.), заряд пока не декодирован",
                items.len()
            ),
            Err(e) => format!("IO Graphite 2 FE: ошибка HID ({e})"),
        }
    }

    pub fn run_diag() -> Result<()> {
        println!("\n=== IO Graphite 2 FE HID discovery ===");
        let items = enumerate()?;
        if items.is_empty() {
            println!("No HID interface found for VID:PID {VID:04X}:{PID:04X}");
        }
        for (i, d) in items.iter().enumerate() {
            println!(
                "[{}] VID:PID={:04X}:{:04X} interface={} usage_page={:04X} usage={:04X} manufacturer={:?} product={:?}",
                i + 1, VID, PID, d.interface_number, d.usage_page, d.usage,
                d.manufacturer, d.product
            );
        }
        println!("Battery percentage: NOT DECODED (no invented values).");
        Ok(())
    }
