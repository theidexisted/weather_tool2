// Windows: 使用 windows 子系统，不显示控制台窗口
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod alert;
mod logger;
mod notification;
mod weather;

use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tray_icon::{TrayIcon, TrayIconBuilder};
use winit::application::ApplicationHandler;
use winit::event_loop::{ActiveEventLoop, EventLoop};

/// 默认定时检查的小时（24小时制），可通过环境变量 GAODE_SCHEDULE_HOUR 覆盖
const DEFAULT_CHECK_HOUR: u32 = 18;

/// 托盘图标 — 编译时嵌入 64x64 蓝色 PNG
/// CI 阶段生成此文件
const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

/// 解析内嵌 PNG 为 tray-icon 需要的 RGBA 图标
fn load_tray_icon() -> tray_icon::Icon {
    let img = image::load_from_memory(ICON_PNG)
        .expect("无法加载内嵌图标")
        .into_rgba8();
    let (w, h) = img.dimensions();
    tray_icon::Icon::from_rgba(img.into_raw(), w, h).expect("无法创建托盘图标")
}

/// 解析 GAODE_SCHEDULE_HOUR 环境变量
fn parse_check_hour() -> u32 {
    match std::env::var("GAODE_SCHEDULE_HOUR") {
        Ok(val) => match val.parse::<u32>() {
            Ok(h) if h <= 23 => h,
            _ => {
                logger::warn(&format!(
                    "GAODE_SCHEDULE_HOUR={} 无效 (需要0-23)，使用默认值 {}",
                    val, DEFAULT_CHECK_HOUR
                ));
                DEFAULT_CHECK_HOUR
            }
        },
        Err(_) => DEFAULT_CHECK_HOUR,
    }
}

/// 执行天气检查
fn check_weather(api_key: &str, adcode: &str) {
    logger::info("开始天气检查...");

    match weather::fetch_weather(api_key, adcode) {
        Ok(forecast) => {
            let alerts = alert::check(&forecast);
            if alerts.is_empty() {
                logger::info("天气正常，无需提醒");
            } else {
                let title = alert::build_notification_title(&forecast, &alerts);
                let body = alert::build_notification_body(&forecast, &alerts);
                notification::show(&title, &body);
            }
        }
        Err(e) => {
            logger::error(&format!("天气检查失败: {}", e));
            notification::show_error(&format!("天气检查失败: {}", e));
        }
    }
}

/// 在独立线程中执行天气检查（避免阻塞事件循环）
fn check_weather_async(api_key: &str, adcode: &str) {
    let api_key = api_key.to_string();
    let adcode = adcode.to_string();
    std::thread::spawn(move || {
        check_weather(&api_key, &adcode);
    });
}

// 菜单项 ID 常量
const MENU_CHECK_NOW: &str = "check_now";
const MENU_OPEN_LOG: &str = "open_log";
const MENU_QUIT: &str = "quit";

struct App {
    api_key: String,
    adcode: String,
    check_hour: u32,
    last_check_date: Arc<Mutex<Option<String>>>,
    last_tick: Instant,
    _tray_icon: Option<TrayIcon>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // 处理菜单事件
        if let Ok(event) = MenuEvent::receiver().try_recv() {
            match event.id().0.as_str() {
                MENU_CHECK_NOW => {
                    logger::info("用户点击: 立即检查");
                    check_weather_async(&self.api_key, &self.adcode);
                }
                MENU_OPEN_LOG => {
                    logger::info("用户点击: 打开日志文件");
                    if let Some(path) = logger::log_file_path() {
                        let _ = open::that(path);
                    }
                }
                MENU_QUIT => {
                    logger::info("用户点击: 退出");
                    event_loop.exit();
                }
                _ => {}
            }
        }

        // 每 60 秒检查一次是否到了定时检查时间
        if self.last_tick.elapsed().as_secs() >= 60 {
            self.last_tick = Instant::now();

            let now = chrono::Local::now();
            let today = now.format("%Y-%m-%d").to_string();
            let hour = now.hour();

            let mut last_date = self.last_check_date.lock().unwrap();
            if hour == self.check_hour && last_date.as_deref() != Some(&today) {
                *last_date = Some(today.clone());
                drop(last_date);
                logger::info(&format!("定时触发: {} {}:00", today, self.check_hour));
                check_weather_async(&self.api_key, &self.adcode);
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        _event: winit::event::WindowEvent,
    ) {
    }
}

use chrono::Timelike;

fn main() {
    // 初始化日志
    logger::init();
    logger::info("=== 应用启动 ===");

    // 读取环境变量
    let api_key = match std::env::var("GAODE_KEY") {
        Ok(k) if !k.is_empty() => k,
        _ => {
            logger::error("环境变量 GAODE_KEY 未设置");
            notification::show_error("请设置环境变量 GAODE_KEY 后重新启动");
            std::process::exit(1);
        }
    };

    let adcode = match std::env::var("GAODE_ADCODE") {
        Ok(a) if !a.is_empty() => a,
        _ => {
            logger::error("环境变量 GAODE_ADCODE 未设置");
            notification::show_error("请设置环境变量 GAODE_ADCODE 后重新启动");
            std::process::exit(1);
        }
    };

    let check_hour = parse_check_hour();
    logger::info(&format!(
        "配置: GAODE_ADCODE={}, 定时检查={}:00",
        adcode, check_hour
    ));

    // 注册开机自启
    let auto_launch_result = {
        let mut builder = auto_launch::AutoLaunchBuilder::new();
        builder.set_app_name("WeatherTool");
        builder.set_app_path(&std::env::current_exe().unwrap().to_string_lossy());
        builder.build()
    };
    match auto_launch_result {
        Ok(auto_launch) => {
            if let Err(e) = auto_launch.enable() {
                logger::warn(&format!("注册开机自启失败: {}", e));
            } else {
                logger::info("已注册开机自启");
            }
        }
        Err(e) => logger::warn(&format!("创建开机自启配置失败: {}", e)),
    }

    // 启动时立即检查一次
    check_weather(&api_key, &adcode);

    // 创建事件循环（不创建窗口）
    let event_loop = EventLoop::new().expect("无法创建事件循环");

    // Linux: 需要在 GTK 线程中创建托盘
    #[cfg(target_os = "linux")]
    {
        gtk::init().expect("无法初始化 GTK");
    }

    // 创建菜单
    let menu = Menu::new();
    let item_check = MenuItem::with_id(MENU_CHECK_NOW, "立即检查", true, None);
    let item_log = MenuItem::with_id(MENU_OPEN_LOG, "打开日志文件", true, None);
    let item_quit = MenuItem::with_id(MENU_QUIT, "退出", true, None);

    menu.append(&item_check).unwrap();
    menu.append(&item_log).unwrap();
    menu.append(&PredefinedMenuItem::separator()).unwrap();
    menu.append(&item_quit).unwrap();

    // 创建托盘图标
    let icon = load_tray_icon();
    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("天气提醒工具 - 运行中")
        .with_icon(icon)
        .build()
        .expect("无法创建托盘图标");

    logger::info("系统托盘初始化完成");
    logger::info(&format!("定时器已启动, 每天 {}:00 检查天气", check_hour));

    // 运行事件循环
    let mut app = App {
        api_key,
        adcode,
        check_hour,
        last_check_date: Arc::new(Mutex::new(None)),
        last_tick: Instant::now(),
        _tray_icon: Some(tray_icon),
    };

    event_loop.run_app(&mut app).expect("事件循环异常退出");
}
