use esp_idf_sys as _;
use std::ffi::CString;
use std::{thread, time::Duration};

// WiFi credentials from environment variables (set in cfg.toml)
const SSID: &str = env!("WIFI_SSID");
const PASSWORD: &str = env!("WIFI_PASSWORD");

pub fn init() {
    // Initialize NVS (required for WiFi)
    init_nvs();

    // Initialize WiFi
    init_wifi();

    // Connect to WiFi
    connect_wifi();

    // Wait for IP
    wait_for_ip();
}

fn init_nvs() {
    unsafe {
        let ret = esp_idf_sys::nvs_flash_init();
        if ret == esp_idf_sys::ESP_ERR_NVS_NO_FREE_PAGES
            || ret == esp_idf_sys::ESP_ERR_NVS_NEW_VERSION_FOUND
        {
            esp_idf_sys::nvs_flash_erase();
            esp_idf_sys::nvs_flash_init();
        }
    }
    println!("NVS initialized");
}

fn init_wifi() {
    unsafe {
        // Initialize TCP/IP stack
        esp_idf_sys::esp_netif_init();

        // Create event loop
        esp_idf_sys::esp_event_loop_create_default();

        // Create default WiFi station
        esp_idf_sys::esp_netif_create_default_wifi_sta();

        // Initialize WiFi with default config
        let cfg = esp_idf_sys::wifi_init_config_t {
            osi_funcs: core::ptr::addr_of_mut!(esp_idf_sys::g_wifi_osi_funcs),
            wpa_crypto_funcs: esp_idf_sys::g_wifi_default_wpa_crypto_funcs,
            static_rx_buf_num: 10,
            dynamic_rx_buf_num: 32,
            tx_buf_type: 1,
            static_tx_buf_num: 0,
            dynamic_tx_buf_num: 32,
            cache_tx_buf_num: 0,
            csi_enable: 0,
            ampdu_rx_enable: 1,
            ampdu_tx_enable: 1,
            amsdu_tx_enable: 0,
            nvs_enable: 1,
            nano_enable: 0,
            rx_ba_win: 6,
            wifi_task_core_id: 0,
            beacon_max_len: 752,
            mgmt_sbuf_num: 32,
            feature_caps: 1,
            sta_disconnected_pm: false,
            espnow_max_encrypt_num: 7,
            magic: 0x1F2F3F4F,
            ..Default::default()
        };

        esp_idf_sys::esp!(esp_idf_sys::esp_wifi_init(&cfg)).unwrap();
        esp_idf_sys::esp!(esp_idf_sys::esp_wifi_set_mode(
            esp_idf_sys::wifi_mode_t_WIFI_MODE_STA
        ))
        .unwrap();
    }
    println!("WiFi initialized");
}

fn connect_wifi() {
    unsafe {
        let ssid_cstr = CString::new(SSID).unwrap();
        let password_cstr = CString::new(PASSWORD).unwrap();

        let mut wifi_config = esp_idf_sys::wifi_config_t {
            sta: esp_idf_sys::wifi_sta_config_t {
                ssid: [0; 32],
                password: [0; 64],
                scan_method: esp_idf_sys::wifi_scan_method_t_WIFI_FAST_SCAN,
                bssid_set: false,
                bssid: [0; 6],
                channel: 0,
                listen_interval: 0,
                sort_method: esp_idf_sys::wifi_sort_method_t_WIFI_CONNECT_AP_BY_SIGNAL,
                threshold: esp_idf_sys::wifi_scan_threshold_t {
                    rssi: 0,
                    authmode: esp_idf_sys::wifi_auth_mode_t_WIFI_AUTH_WPA2_PSK,
                },
                pmf_cfg: esp_idf_sys::wifi_pmf_config_t {
                    capable: true,
                    required: false,
                },
                ..Default::default()
            },
        };

        // Copy SSID
        let ssid_bytes = ssid_cstr.as_bytes();
        wifi_config.sta.ssid[..ssid_bytes.len()].copy_from_slice(ssid_bytes);

        // Copy password
        let password_bytes = password_cstr.as_bytes();
        wifi_config.sta.password[..password_bytes.len()].copy_from_slice(password_bytes);

        esp_idf_sys::esp!(esp_idf_sys::esp_wifi_set_config(
            esp_idf_sys::wifi_interface_t_WIFI_IF_STA,
            &mut wifi_config
        ))
        .unwrap();

        esp_idf_sys::esp!(esp_idf_sys::esp_wifi_start()).unwrap();
        esp_idf_sys::esp!(esp_idf_sys::esp_wifi_connect()).unwrap();
    }
    println!("WiFi connection initiated");
}

fn wait_for_ip() {
    println!("Waiting for IP address...");
    for i in 0..30 {
        thread::sleep(Duration::from_secs(1));

        unsafe {
            let mut ip_info = esp_idf_sys::esp_netif_ip_info_t {
                ip: esp_idf_sys::esp_ip4_addr_t { addr: 0 },
                netmask: esp_idf_sys::esp_ip4_addr_t { addr: 0 },
                gw: esp_idf_sys::esp_ip4_addr_t { addr: 0 },
            };

            let netif = esp_idf_sys::esp_netif_get_handle_from_ifkey(
                b"WIFI_STA_DEF\0".as_ptr() as *const u8
            );

            if !netif.is_null() {
                esp_idf_sys::esp_netif_get_ip_info(netif, &mut ip_info);
                if ip_info.ip.addr != 0 {
                    println!(
                        "Got IP address: {}.{}.{}.{}",
                        ip_info.ip.addr & 0xFF,
                        (ip_info.ip.addr >> 8) & 0xFF,
                        (ip_info.ip.addr >> 16) & 0xFF,
                        (ip_info.ip.addr >> 24) & 0xFF
                    );
                    return;
                }
            }
        }

        if i % 5 == 0 {
            println!("Still waiting for IP... ({}/30)", i);
        }
    }

    panic!("Failed to get IP address within 30 seconds");
}
