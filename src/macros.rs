#[macro_export]
macro_rules! timed {
    ($part:expr, $f:expr $(,$arg:expr)*) => {
        {
            let start = std::time::Instant::now();
            let result = $f($(std::hint::black_box($arg)),*);
            println!("Part #{} Answer {:?}", $part, result);
            let duration = start.elapsed();
            println!(
                "Time elapsed in Part #{} is: {:?}",
                $part, duration
            );
        }
    };
}
