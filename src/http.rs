use std::ffi::CString;

// Server URL from environment variable (set in cfg.toml)
const SERVER_URL: &str = env!("SERVER_URL");

pub fn handle_movement() {
    unsafe {
        // Create null-terminated URL string using CString
        let url = CString::new(SERVER_URL).unwrap();

        // Create HTTP client config
        let http_config = esp_idf_sys::esp_http_client_config_t {
            url: url.as_ptr() as *const u8,
            method: esp_idf_sys::esp_http_client_method_t_HTTP_METHOD_POST,
            timeout_ms: 5000,
            ..Default::default()
        };

        // Create client
        let client = esp_idf_sys::esp_http_client_init(&http_config);
        if client.is_null() {
            println!("Failed to create HTTP client");
            return;
        }

        // Perform request
        let err = esp_idf_sys::esp_http_client_perform(client);

        if err == esp_idf_sys::ESP_OK {
            let status_code = esp_idf_sys::esp_http_client_get_status_code(client);
            println!("HTTP POST successful! Status: {}", status_code);

            if status_code == 200 {
                println!("Motion detected and sent successfully!");
            }
        } else {
            println!("HTTP POST failed with error code: {}", err);
        }

        // Cleanup
        esp_idf_sys::esp_http_client_cleanup(client);
    }
}
