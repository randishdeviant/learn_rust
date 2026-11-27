fn main() {
    hitung_mundur();
    bagi_dua();
    factorial();
}

fn hitung_mundur() {
    for i in (1..=5).rev() {
        println!("Hitung mundur: {i}");
    }

    println!("START");
}

fn bagi_dua() {
    let mut n = 64;

    println!("\n\nNilai n: {n}");

    while n > 1 {
        n /= 2;
        println!("Nilai n: {n}",)
    }
}

fn factorial() {
    let mut count = 5;
    let mut result = 1;

    let factorial = loop {
        result *= count;
        count -= 1;

        if count == 0 {
            break result;
        }
    };

    println!("\n\nfaktorial dari 5 adalah {factorial}")
}
