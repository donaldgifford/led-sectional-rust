mod led_driver;
mod metar_client;
mod provisioning;
mod wifi;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::gpio::{AnyOutputPin, OutputPin, Pins};
use esp_idf_svc::hal::prelude::*;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use led_driver::LedDriver;
use led_sectional_core::config::Config;
use led_sectional_core::led::{
    update_leds_from_metars, LedState, COLOR_CONNECTED, COLOR_CONNECTING, COLOR_FETCH_ERROR,
    COLOR_LIGHTNING, COLOR_UNKNOWN,
};
use led_sectional_core::metar;
use log::{error, info, warn};
use std::time::{Duration, Instant};

/// Config compiled into the firmware: `cfg.toml` at the repository root if it
/// exists, otherwise `cfg.toml.example`. `build.rs` picks the file.
const DEFAULT_CONFIG_TOML: &str = include_str!(concat!(env!("OUT_DIR"), "/cfg.toml"));

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    info!("LED Sectional booting...");

    let peripherals = Peripherals::take().expect("failed to take peripherals");
    let sysloop = EspSystemEventLoop::take().expect("failed to take event loop");
    let nvs = EspDefaultNvsPartition::take().expect("failed to take NVS partition");

    // Load the config that was compiled in
    let config = Config::from_toml(DEFAULT_CONFIG_TOML).expect("failed to parse default config");
    info!(
        "Config loaded: {} airports, {} LEDs",
        config.airports.len(),
        config.num_leds()
    );

    // Initialize LED state
    let mut led_state = LedState::new(config.num_leds(), config.settings.brightness);
    led_state.set_all(COLOR_CONNECTING);

    // Initialize the LED strip on the configured data pin and show the boot colour
    let data_pin = select_data_pin(peripherals.pins, config.settings.data_pin);
    let mut led_driver = LedDriver::new(peripherals.rmt.channel0, data_pin)
        .expect("failed to initialize LED driver");
    show(&mut led_driver, &led_state);

    // Mapping aid: light one LED at a time instead of running normally
    if cfg!(feature = "led-chase") {
        run_led_chase(&config, &mut led_state, &mut led_driver);
    }

    // Resolve WiFi credentials: NVS first, then TOML config, else provisioning
    let credentials = resolve_wifi_credentials(&nvs, &config);

    match credentials {
        Some((ssid, password)) => {
            // Connect to WiFi
            let mut wifi_mgr = wifi::WifiManager::new(peripherals.modem, sysloop, nvs.clone())
                .expect("failed to create WiFi manager");

            match wifi_mgr.connect_sta(&ssid, &password) {
                Ok(()) => {
                    info!("WiFi connected");
                    led_state.set_all(COLOR_CONNECTED);
                    show(&mut led_driver, &led_state);
                    std::thread::sleep(Duration::from_millis(500));
                }
                Err(e) => {
                    error!("WiFi connection failed: {:?}", e);
                    led_state.set_all(COLOR_FETCH_ERROR);
                    show(&mut led_driver, &led_state);
                    // Connection failed — could enter provisioning here
                    // For MVP, log and continue (will retry on next reboot)
                }
            }

            run_main_loop(&config, &mut led_state, &mut led_driver);
        }
        None => {
            warn!("No WiFi credentials found — starting captive portal");
            led_state.set_all(COLOR_CONNECTING);
            show(&mut led_driver, &led_state);

            if let Err(e) = provisioning::start_captive_portal(peripherals.modem, sysloop, nvs) {
                error!("Captive portal failed: {:?}", e);
            }
            // start_captive_portal reboots on success or timeout, so we shouldn't reach here
        }
    }
}

/// Main application loop: fetch METARs, update LEDs, animate lightning.
fn run_main_loop(config: &Config, led_state: &mut LedState, led_driver: &mut LedDriver<'_>) {
    info!("Entering main loop");

    let airport_codes = config.metar_airport_codes();
    let fetch_interval = Duration::from_secs(config.settings.request_interval_secs);
    let mut last_fetch = Instant::now() - fetch_interval; // Force immediate first fetch
    let client = metar_client::MetarClient::new();

    loop {
        if last_fetch.elapsed() >= fetch_interval {
            info!("Fetching METAR data...");

            let code_refs: Vec<&str> = airport_codes.iter().copied().collect();
            match client.fetch(&code_refs) {
                Ok(reports) => {
                    info!("Received {} METAR reports", reports.len());
                    let metar_map = metar::metars_by_icao(reports);
                    let lightning = update_leds_from_metars(
                        led_state,
                        &config.airports,
                        &metar_map,
                        config.settings.wind_threshold_kt,
                        config.settings.do_winds,
                    );
                    led_state.set_lightning_indices(lightning);
                    last_fetch = Instant::now();
                    show(led_driver, led_state);
                }
                Err(e) => {
                    error!("METAR fetch failed: {}", e);
                    led_state.set_all(COLOR_FETCH_ERROR);
                    show(led_driver, led_state);
                    // Retry sooner (60 seconds)
                    last_fetch = Instant::now() - fetch_interval + Duration::from_secs(60);
                }
            }
        }

        // Lightning animation
        if config.settings.do_lightning && led_state.apply_lightning_flash() {
            show(led_driver, led_state);
            std::thread::sleep(Duration::from_millis(25));
            led_state.restore_lightning();
            show(led_driver, led_state);
        }

        std::thread::sleep(Duration::from_secs(5));
    }
}

/// Light each LED white in turn, forever, logging its number and configured code.
///
/// Used to check the airport list against the wiring: watch the board and the
/// serial log together. Numbers are 1-based, matching the order of the
/// `[[airports]]` entries.
fn run_led_chase(config: &Config, led_state: &mut LedState, led_driver: &mut LedDriver<'_>) -> ! {
    info!(
        "LED chase: lighting {} LEDs one at a time",
        config.num_leds()
    );
    loop {
        for (i, airport) in config.airports.iter().enumerate() {
            led_state.set_all(COLOR_UNKNOWN);
            if led_state.set(i, COLOR_LIGHTNING).is_ok() {
                info!("LED {} -> {}", i + 1, airport.code);
            }
            show(led_driver, led_state);
            std::thread::sleep(Duration::from_millis(2500));
        }
    }
}

/// Write the LED state to the strip, logging rather than failing on a driver error.
fn show(led_driver: &mut LedDriver<'_>, led_state: &LedState) {
    if let Err(e) = led_driver.write(led_state) {
        error!("LED write failed: {:?}", e);
    }
}

/// Pick the GPIO for the LED data line from the `data_pin` setting.
///
/// GPIO 0-10 are the pins broken out on ESP32-C3 dev boards that are free for
/// general use. Anything else falls back to GPIO 2, the default.
fn select_data_pin(pins: Pins, data_pin: u8) -> AnyOutputPin {
    match data_pin {
        0 => pins.gpio0.downgrade_output(),
        1 => pins.gpio1.downgrade_output(),
        2 => pins.gpio2.downgrade_output(),
        3 => pins.gpio3.downgrade_output(),
        4 => pins.gpio4.downgrade_output(),
        5 => pins.gpio5.downgrade_output(),
        6 => pins.gpio6.downgrade_output(),
        7 => pins.gpio7.downgrade_output(),
        8 => pins.gpio8.downgrade_output(),
        9 => pins.gpio9.downgrade_output(),
        10 => pins.gpio10.downgrade_output(),
        other => {
            warn!("data_pin {} is not supported; using GPIO 2", other);
            pins.gpio2.downgrade_output()
        }
    }
}

/// Resolve WiFi credentials: NVS first, then TOML config fallback.
fn resolve_wifi_credentials(
    nvs: &EspDefaultNvsPartition,
    config: &Config,
) -> Option<(String, String)> {
    // Try NVS first
    match wifi::load_credentials(nvs.clone()) {
        Ok(Some((ssid, password))) => return Some((ssid, password)),
        Ok(None) => {}
        Err(e) => warn!("Failed to load NVS credentials: {:?}", e),
    }

    // Fall back to TOML config
    config.wifi.ssid.as_ref().map(|ssid| {
        (
            ssid.clone(),
            config.wifi.password.clone().unwrap_or_default(),
        )
    })
}
