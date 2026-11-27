fn main() {
    println!("total harga: {}", hitung_total(200, 2));
    println!("{}", cek_angka_genap(5));
    println!("{}\n", cek_angka_positif(2));
    cek_umur(89)
}

fn hitung_total(harga: u32, jumlah: u32) -> u32 {
    harga * jumlah
}

fn cek_angka_genap(angka: i8) -> bool {
    angka % 2 == 0
}

fn cek_angka_positif(angka: i8) -> bool {
    angka > 0
}

fn cek_umur(umur: u8) {
    if umur <= 18 {
        println!("Anda masih sangat muda");
    } else if umur > 18 && umur <= 45 {
        println!("Anda sudah dewasa");
    } else if umur > 45 {
        println!("Anda sudah tua");
    }
}
