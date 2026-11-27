fn main() {
    let suhu_celsius = [-10.0, 15.0, 36.5, 0.0];

    for suhu in suhu_celsius {
        println!(
            "Suhu: {suhu}°C = {}°F | Kategori: {}",
            celsius_to_fahrenheit(suhu),
            categorize_temp(suhu)
        )
    }
}

fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

fn categorize_temp(celsius: f64) -> &'static str {
    if celsius < 0.0 {
        "Beku"
    } else if 0.0 <= celsius && celsius <= 30.0 {
        "Normal"
    } else {
        "Panas"
    }
}
