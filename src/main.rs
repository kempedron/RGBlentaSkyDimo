use cpal::traits::{DeviceTrait, HostTrait};
use fltk::valuator::HorNiceSlider;
use fltk::{app, button::Button, frame::Frame, group::Flex, prelude::*, window::Window};
use serialport::{self, SerialPort};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct AppState {
    color: f64,
    brightness: f64,
    saturation: f64,
    rainbow_mod: bool
}

fn main() {
    println!("Hello, world!");
    let port_name = "/dev/ttyUSB0";
    let baud_rate = 115200;

    let port = serialport::new(port_name, baud_rate)
        .timeout(Duration::from_millis(10))
        .open()
        .expect("Error open port");

    let shared_port = Arc::new(Mutex::new(port));
    let state = Arc::new(Mutex::new(AppState {
        color: 1.0, 
        brightness: 0.3,
        saturation: 0.0,
        rainbow_mod: false
    }));
    
   

    let thread_state = Arc::clone(&state);
    let thread_port = Arc::clone(&shared_port);

    std::thread::spawn(move ||{
        loop{
            std::thread::sleep(Duration::from_millis(500));

            let(color, brightness, saturation,is_rainbow) = {
                let st = thread_state.lock().unwrap();
                (st.color,st.brightness,st.saturation,st.rainbow_mod)
            };
            if !is_rainbow{
                let (r,g,b) = hsv_to_rgb(color * 360.0,saturation,1.0);
            
                if let Ok(mut p) = thread_port.lock(){
                    send_package(&mut **p,r,g,b,brightness);
                }
            }
        }
    });
    
    let rainbow_state = Arc::clone(&state);
    let rainbow_port = Arc::clone(&shared_port);

    std::thread::spawn(move ||{
        let mut color = 0.0;
        loop{
            let (is_rainbow,saturat,bright) = {
                let st = rainbow_state.lock().unwrap();
                (st.rainbow_mod, st.saturation, st.brightness)
            };
            if is_rainbow{
                color += 0.002;
                if color > 1.0 {color = 0.0;}
                
                let(r,g,b) = hsv_to_rgb(color * 360.0,saturat,1.0);
                
                if let Ok(mut p) = rainbow_port.try_lock(){
                    send_package(&mut **p,r,g,b,bright);
                }
            }

            std::thread::sleep(Duration::from_millis(30));
        }
    });


    let app = app::App::default();
    app::background(40, 40, 40);
    app::set_visible_focus(false);
    app::set_scheme(app::Scheme::Gtk);
  
    let mut win = Window::default().with_size(400, 300).with_label("SkyKepr");

    let mut flex = Flex::default()
        .with_size(300, 320)
        .center_of_parent()
        .column();

    flex.set_margin(20); 
    flex.set_spacing(10);
    
    let s_state = Arc::clone(&state);
    let mut slider_color = HorNiceSlider::default()
        .with_size(280, 30)
        .with_label("цвет");
    slider_color.set_bounds(0.0, 1.0);
    slider_color.set_color(fltk::enums::Color::from_rgb(60, 60, 60)); // Фон слайдера
    slider_color.set_selection_color(fltk::enums::Color::from_rgb(0, 120, 255)); // Цвет полоски
    slider_color.set_label_color(fltk::enums::Color::White);
    flex.set_size(&slider_color, 20);
    flex.set_spacing(30);

    let mut slider_bright = HorNiceSlider::default()
        .with_size(280, 50)
        .with_label("яркость");
    slider_bright.set_bounds(0.0, 1.0);
    
    slider_bright.set_bounds(0.0, 1.0);
    slider_bright.set_color(fltk::enums::Color::from_rgb(60, 60, 60)); // Фон слайдера
    slider_bright.set_selection_color(fltk::enums::Color::from_rgb(0, 120, 255)); // Цвет полоски
    slider_bright.set_label_color(fltk::enums::Color::White);
    flex.set_size(&slider_bright, 20);
    flex.set_spacing(30);

    let mut slider_saturation = HorNiceSlider::default()
        .with_size(280, 50)
        .with_label("насыщенность");

    slider_saturation.set_bounds(0.0, 1.0);
    slider_saturation.set_bounds(0.0, 1.0);
    slider_saturation.set_color(fltk::enums::Color::from_rgb(60, 60, 60)); // Фон слайдера
    slider_saturation.set_selection_color(fltk::enums::Color::from_rgb(0, 120, 255)); // Цвет полоски
    slider_saturation.set_label_color(fltk::enums::Color::White);
    flex.set_size(&slider_saturation, 20);
    flex.set_spacing(30);
     
    fltk::frame::Frame::default();
    
    let mut btn_rainbow = Button::default()
        .with_size(120,40)
        .with_label("rainbow mode");
    
    btn_rainbow.set_frame(fltk::enums::FrameType::RFlatBox);
    btn_rainbow.set_color(fltk::enums::Color::from_rgb(100,100,100));
    btn_rainbow.set_label_color(fltk::enums::Color::White);

    let r_state = Arc::clone(&state);
    flex.fixed(&btn_rainbow, 45);

    btn_rainbow.set_callback(move |_|{ 
        let mut st = r_state.lock().unwrap();
        st.rainbow_mod = !st.rainbow_mod;
        st.saturation = 1.0;
    });
   
    
    let mut btn_white = Button::default()
        .with_size(120,40)
        .with_label("basic mode");

    btn_white.set_frame(fltk::enums::FrameType::RFlatBox);
    btn_white.set_color(fltk::enums::Color::from_rgb(100,100,100));
    btn_white.set_label_color(fltk::enums::Color::White);

    let w_state = Arc::clone(&state);
    flex.fixed(&btn_white, 45);

    btn_white.set_callback(move |_|{
        let mut st = w_state.lock().unwrap();
        st.rainbow_mod = false;
        st.saturation = 0.0;
        st.brightness = 0.3;
    });

    flex.end();

    let last_update = Arc::new(Mutex::new(Instant::now()));
    let throttle_interval = Duration::from_millis(30);

    let p_c = Arc::clone(&shared_port);
   
    let t_c = Arc::clone(&last_update);

    slider_color.set_callback(move |s| {
        let mut st = s_state.lock().unwrap();
        let mut last_time = t_c.lock().unwrap();
        st.color = s.value();

        if !st.rainbow_mod && last_time.elapsed() >= throttle_interval {
            let (r, g, b) = hsv_to_rgb(st.color * 360.0, st.saturation, 1.0);
            if let Ok(mut p) = p_c.lock() {
                send_package(&mut **p, r, g, b, st.brightness);
                *last_time = Instant::now();
            }
        }
    });

    let p_b = Arc::clone(&shared_port);
    let s_b = Arc::clone(&state);
    let t_b = Arc::clone(&last_update);

    slider_bright.set_callback(move |s| {
        let mut st = s_b.lock().unwrap();
        let mut last_time = t_b.lock().unwrap();

        st.brightness = s.value();

        if !st.rainbow_mod && last_time.elapsed() >= throttle_interval {
            let (r, g, b) = hsv_to_rgb(st.color * 360.0, st.saturation, 1.0);
            if let Ok(mut p) = p_b.lock() {
                send_package(&mut **p, r, g, b, st.brightness);
                *last_time = Instant::now();
            }
        }
    });

    let p_s = Arc::clone(&shared_port);
    let s_s = Arc::clone(&state);
    let t_s = Arc::clone(&last_update);

    slider_saturation.set_callback(move |s| {
        let mut st = s_s.lock().unwrap();
        let mut last_time = t_s.lock().unwrap();

        st.saturation = s.value();

        if !st.rainbow_mod && last_time.elapsed() >= throttle_interval{
            let (r,g,b) = hsv_to_rgb(st.color * 360.0,st.saturation, 1.0);
            if let Ok(mut p) = p_s.lock(){
                send_package(&mut **p,r,g,b,st.brightness);
                *last_time = Instant::now();
            }
        }
    });

   

    win.end();
    win.show();

    app.run().unwrap();
}

fn send_package(port: &mut dyn SerialPort, r: u8, g: u8, b: u8, brightness: f64) {
    let mut packet = Vec::with_capacity(195);

    let prefix = [
        0x1b, 0x00, 0x20, 0x1a, 0x8d, 0xa4, 0x8c, 0xa7, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x09,
        0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x02, 0x03, 0xa8, 0x00, 0x00, 0x00,
    ];

    let r_new = (r as f64 * brightness) as u8;
    let g_new = (g as f64 * brightness) as u8;
    let b_new = (b as f64 * brightness) as u8;

    packet.extend_from_slice(&prefix);

    packet.extend_from_slice(b"Ada");
    packet.push(0x00);
    packet.push(0x00);
    packet.push(0x36);

    for _ in 0..54 {
        packet.push(r_new);
        packet.push(g_new);
        packet.push(b_new);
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

