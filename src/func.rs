use rand::Rng;

pub fn rand_symbol<'a>(arr: &[&'a str]) -> &'a str {
    let mut count = 0;
    for _i in arr {
        count += 1;
    }

    let num = rand::rng().random_range(0..=count);

    for (i, n) in arr.into_iter().enumerate() {
        if i == num as usize {
            return n;
        }
    }

    "a" // will never be returned
}
