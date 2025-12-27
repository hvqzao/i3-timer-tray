use gtk::prelude::*;
use libappindicator::{AppIndicator, AppIndicatorStatus};
use std::cell::RefCell;
use std::rc::Rc;
use std::fs;
use std::io::Write;

const TIMER_FILE: &str = "/dev/shm/timer-tray";

#[derive(Clone, Copy, PartialEq)]
enum TimerState {
    Stopped,
    Running,
    Paused,
}

struct Timer {
    seconds: u32,
    state: TimerState,
}

impl Timer {
    fn new() -> Self {
        Timer {
            seconds: 0,
            state: TimerState::Stopped,
        }
    }

    fn start(&mut self) {
        self.state = TimerState::Running;
    }

    fn pause(&mut self) {
        if self.state == TimerState::Running {
            self.state = TimerState::Paused;
        }
    }

    fn stop(&mut self) {
        self.state = TimerState::Stopped;
    }

    fn reset(&mut self) {
        self.seconds = 0;
        self.state = TimerState::Stopped;
    }

    fn tick(&mut self) {
        if self.state == TimerState::Running {
            self.seconds += 1;
            // Reset after 24 hours (86400 seconds)
            if self.seconds >= 86400 {
                self.seconds = 0;
            }
        }
    }

    fn format(&self) -> String {
        if self.state == TimerState::Stopped && self.seconds == 0 {
            "-".to_string()
        } else {
            let hours = self.seconds / 3600;
            let minutes = (self.seconds % 3600) / 60;
            let seconds = self.seconds % 60;
            format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
        }
    }
}

fn update_timer_file(text: &str) {
    if let Ok(mut file) = fs::File::create(TIMER_FILE) {
        let _ = file.write_all(text.as_bytes());
    }
}

fn main() {
    gtk::init().expect("Failed to initialize GTK");

    let timer = Rc::new(RefCell::new(Timer::new()));
    
    // Create menu
    let mut menu = gtk::Menu::new();
    
    let start_item = gtk::MenuItem::with_label("Start Timer");
    let pause_item = gtk::MenuItem::with_label("Pause Timer");
    let stop_item = gtk::MenuItem::with_label("Stop Timer");
    let reset_item = gtk::MenuItem::with_label("Reset Timer");
    let separator = gtk::SeparatorMenuItem::new();
    let exit_item = gtk::MenuItem::with_label("Exit");
    
    menu.append(&start_item);
    menu.append(&pause_item);
    menu.append(&stop_item);
    menu.append(&reset_item);
    menu.append(&separator);
    menu.append(&exit_item);
    menu.show_all();

    // Create app indicator
    let mut indicator = AppIndicator::new("timer-tray", "");
    indicator.set_status(AppIndicatorStatus::Active);
    indicator.set_icon_theme_path("/usr/share/icons/hicolor");
    indicator.set_icon_full("appointment-new", "Timer");
    indicator.set_label("-", "");
    indicator.set_menu(&mut menu);

    // Wrap indicator in Rc<RefCell<>> for shared mutable access
    let indicator = Rc::new(RefCell::new(indicator));

    // Initial file write
    update_timer_file("-");

    // Clone for menu handlers
    let timer_clone = timer.clone();
    start_item.connect_activate(move |_| {
        let mut t = timer_clone.borrow_mut();
        t.start();
    });

    let timer_clone = timer.clone();
    pause_item.connect_activate(move |_| {
        let mut t = timer_clone.borrow_mut();
        t.pause();
    });

    let timer_clone = timer.clone();
    stop_item.connect_activate(move |_| {
        let mut t = timer_clone.borrow_mut();
        t.stop();
    });

    let timer_clone = timer.clone();
    reset_item.connect_activate(move |_| {
        let mut t = timer_clone.borrow_mut();
        t.reset();
    });

    exit_item.connect_activate(|_| {
        // Clean up file on exit
        let _ = fs::remove_file(TIMER_FILE);
        gtk::main_quit();
    });

    // Timer update loop
    let timer_clone = timer.clone();
    let indicator_clone = indicator.clone();
    glib::timeout_add_seconds_local(1, move || {
        let mut t = timer_clone.borrow_mut();
        t.tick();
        drop(t); // Release borrow
        
        let display_text = timer_clone.borrow().format();
        
        // Update indicator label
        indicator_clone.borrow_mut().set_label(&display_text, "");
        
        // Update file for i3status
        update_timer_file(&display_text);
        
        glib::ControlFlow::Continue
    });
    
    gtk::main();
}
