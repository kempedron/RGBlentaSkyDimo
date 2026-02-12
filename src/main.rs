use fltk::valuator::HorNiceSlider;
use fltk::{app, button::Button, frame::Frame, group::Flex, prelude::*, window::Window};
use serialport::{self, SerialPort};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    println!("Hello, world!");
    let port_name = "/dev/ttyUSB0";
    let baud_rate = 115200;

    let port = serialport::new(port_name, baud_rate)
        .timeout(Duration::from_millis(10))
        .open()
        .expect("Error open port");

    let shared_port = Arc::new(Mutex::new(port));

    let app = app::App::default();
    let mut win = Window::default().with_size(300, 200).with_label("SkyKepr");

    let flex = Flex::default()
        .with_size(280, 150)
        .center_of_parent()
        .column();

    let mut btn1 = Button::default().with_label("red");
    let mut btn2 = Button::default().with_label("white");
    let mut btn3 = Button::default().with_label("off");

    flex.end();

    let p1 = Arc::clone(&shared_port);
    btn1.set_callback(move |_| {
        let mut p = p1.lock().unwrap();
        send_package(&mut **p, 255, 0, 0);
        println!("Send: Red");
    });

    let p2 = Arc::clone(&shared_port);
    btn2.set_callback(move |_| {
        let mut p = p2.lock().unwrap();
        send_package(&mut **p, 255, 255, 255);
        println!("Send: White");
    });

    let p3 = Arc::clone(&shared_port);
    btn3.set_callback(move |_| {
        let mut p = p3.lock().unwrap();
        send_package(&mut **p, 0, 0, 0);
        println!("Send: off");
    });

    let mut slider = HorNiceSlider::default()
        .with_size(280, 30)
        .with_label("Смена цвета");

    let p_slider = Arc::clone(&shared_port);

    slider.set_callback(move |s| {
        let val = s.value(); // Получаем значение от 0.0 до 1.0
        let (r, g, b) = hsv_to_rgb(val * 360.0, 1.0, 1.0); // Переводим в RGB

        if let Ok(mut p) = p_slider.lock() {
            send_package(&mut **p, r, g, b);
        }
    });

    win.end();
    win.show();

    app.run().unwrap();
}

fn send_package(port: &mut dyn SerialPort, r: u8, g: u8, b: u8) {
    let mut packet = Vec::with_capacity(195); // Размер твоего файла 0xc3

    // 1. ПРЕФИКС (27 байт в точности из дампа)
    let prefix = [
        0x1b, 0x00, 0x20, 0x1a, 0x8d, 0xa4, 0x8c, 0xa7, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x09,
        0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x02, 0x03, 0xa8, 0x00, 0x00, 0x00,
    ];
    packet.extend_from_slice(&prefix);

    // 2. ЗАГОЛОВОК ADALIGHT (6 байт)
    packet.extend_from_slice(b"Ada"); // 'A', 'd', 'a'

    // В дампе после Ada идет: 36 ff 00.
    // Это критически важные байты синхронизации для твоего контроллера.
    packet.push(0x36);
    packet.push(0xff);
    packet.push(0x00);

    // 3. ДАННЫЕ (RGB)
    // В дампе 54 повторения (всего до 0xc3 адреса)
    for _ in 0..54 {
        packet.push(r);
        packet.push(g);
        packet.push(b);
    }

    // 4. ОТПРАВКА
    if let Err(e) = port.write_all(&packet) {
        eprintln!("Write error: {}", e);
    }
    let _ = port.flush();
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = match h as i32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    (
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}
