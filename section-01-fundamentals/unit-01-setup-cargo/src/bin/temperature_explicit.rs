fn main() {
    let celsius: f64 = 25.0;

    // Faktor 9/5 mengubah skala per derajat; tambahan 32 menggeser titik nol.
    let scaled_celsius = celsius * 9.0 / 5.0;
    let fahrenheit_offset = 32.0;
    let fahrenheit = scaled_celsius + fahrenheit_offset;

    println!("{celsius} °C = {fahrenheit} °F");
}
