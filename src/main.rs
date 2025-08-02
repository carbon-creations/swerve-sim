use std::{thread, time::Duration};

fn easing_curve(t: f64) -> f64 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        -1.0 + (4.0 - 2.0 * t) * t
    }
}

fn main() {
    let start = 172.0;
    let end = 1811.0;
    let duration = 3.0;
    let update_rate = 0.01_f64;

    let steps = (duration / update_rate).ceil() as usize;
    let value_range = end - start;

    for i in 0..steps {
        let current_time = i as f64 * update_rate;
        let norm_time = (current_time / duration).min(1.0);
        let eased_progres = easing_curve(norm_time);
        let current_value = start + value_range * eased_progres;

        println!("{:.2}", current_value);
        //thread::sleep(Duration::from_secs_f64(update_rate));
    }
}
