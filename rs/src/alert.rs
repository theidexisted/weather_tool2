use crate::logger;
use crate::weather::{DayCast, WeatherForecast};

// 天气阈值默认值
const DEFAULT_TEMP_THRESHOLD: i32 = 8; // 大幅升降温温差阈值 (°C)
const DEFAULT_COLD_THRESHOLD: i32 = 8; // 寒潮气温阈值 (°C)，最低温低于此值触发
const DEFAULT_HEAT_THRESHOLD: i32 = 35; // 高温阈值 (°C)，最高温高于此值触发
const DEFAULT_WIND_THRESHOLD: i32 = 4; // 大风阈值（级），风力达到此值触发

/// 从环境变量读取 i32 阈值，失败则返回默认值
fn env_threshold(name: &str, default: i32) -> i32 {
    match std::env::var(name) {
        Ok(val) => match val.parse::<i32>() {
            Ok(v) => v,
            Err(_) => {
                logger::warn(&format!("{}={} 无效，使用默认值 {}", name, val, default));
                default
            }
        },
        Err(_) => default,
    }
}

fn temp_threshold() -> i32 {
    env_threshold("WEATHER_TEMP_THRESHOLD", DEFAULT_TEMP_THRESHOLD)
}

fn cold_threshold() -> i32 {
    env_threshold("WEATHER_COLD_THRESHOLD", DEFAULT_COLD_THRESHOLD)
}

fn heat_threshold() -> i32 {
    env_threshold("WEATHER_HEAT_THRESHOLD", DEFAULT_HEAT_THRESHOLD)
}

fn wind_threshold() -> i32 {
    env_threshold("WEATHER_WIND_THRESHOLD", DEFAULT_WIND_THRESHOLD)
}

// 恶劣天气关键词
const RAIN_KEYWORDS: &[&str] = &["中雨", "大雨", "暴雨", "大暴雨", "特大暴雨"];
const SNOW_KEYWORDS: &[&str] = &["小雪", "中雪", "大雪", "暴雪", "雨夹雪"];
const STORM_KEYWORDS: &[&str] = &["雷阵雨", "冰雹"];

// 日期标签
const DAY_LABELS: &[&str] = &["今天", "明天", "后天", "大后天"];

/// 天气告警
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct WeatherAlert {
    pub alert_type: String,
    pub icon: String,
    pub date: String,
    pub label: String,
    pub detail: String,
}

impl std::fmt::Display for WeatherAlert {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.icon, self.detail)
    }
}

/// 检测异常天气，返回告警列表
pub fn check(forecast: &WeatherForecast) -> Vec<WeatherAlert> {
    let casts = &forecast.casts;
    let mut alerts = Vec::new();

    if casts.is_empty() {
        return alerts;
    }

    // 今天的最高温，用于判断大幅升降温
    let today_high = casts[0].day_temp;

    // 只检测明天和后天 (index 1, 2)
    let end = std::cmp::min(3, casts.len());
    for i in 1..end {
        let cast = &casts[i];
        let label = if i < DAY_LABELS.len() {
            DAY_LABELS[i]
        } else {
            "后天"
        };
        let weathers = [&cast.day_weather, &cast.night_weather];

        // 大幅升降温（与今天对比）
        let temp_diff = cast.day_temp - today_high;
        if temp_diff.abs() >= temp_threshold() as f64 {
            let direction = if temp_diff > 0.0 { "升温" } else { "降温" };
            alerts.push(WeatherAlert {
                alert_type: "大幅升降温".to_string(),
                icon: "🌡️".to_string(),
                date: cast.date.clone(),
                label: label.to_string(),
                detail: format!(
                    "{}({}) 最高温{}°C，较今天{}{}°C",
                    label,
                    cast.short_date(),
                    cast.day_temp as i32,
                    direction,
                    temp_diff.abs() as i32
                ),
            });
        }

        // 中雨及以上
        check_keywords(
            cast,
            label,
            &weathers,
            RAIN_KEYWORDS,
            "强降雨",
            "🌧️",
            " — 提醒关窗、备伞、减少出门",
            &mut alerts,
        );

        // 雪
        check_keywords(
            cast,
            label,
            &weathers,
            SNOW_KEYWORDS,
            "降雪",
            "❄️",
            " — 注意防寒保暖、路面湿滑小心出行",
            &mut alerts,
        );

        // 雷暴/冰雹
        check_keywords(
            cast,
            label,
            &weathers,
            STORM_KEYWORDS,
            "雷暴/冰雹",
            "⛈️",
            " — 避免出门、远离窗户",
            &mut alerts,
        );

        // 大风
        let max_power = cast.max_power();
        if max_power >= wind_threshold() {
            alerts.push(WeatherAlert {
                alert_type: "大风".to_string(),
                icon: "🌬️".to_string(),
                date: cast.date.clone(),
                label: label.to_string(),
                detail: format!(
                    "{}({}) 风力{}级 — 提醒关好门窗",
                    label,
                    cast.short_date(),
                    max_power
                ),
            });
        }

        // 高温
        if cast.day_temp >= heat_threshold() as f64 {
            alerts.push(WeatherAlert {
                alert_type: "高温".to_string(),
                icon: "🔥".to_string(),
                date: cast.date.clone(),
                label: label.to_string(),
                detail: format!(
                    "{}({}) 最高温{}°C — 注意防暑降温、减少户外活动",
                    label,
                    cast.short_date(),
                    cast.day_temp as i32
                ),
            });
        }

        // 寒潮
        if cast.night_temp <= cold_threshold() as f64 {
            alerts.push(WeatherAlert {
                alert_type: "寒潮".to_string(),
                icon: "🥶".to_string(),
                date: cast.date.clone(),
                label: label.to_string(),
                detail: format!(
                    "{}({}) 最低温{}°C — 提醒添衣保暖",
                    label,
                    cast.short_date(),
                    cast.night_temp as i32
                ),
            });
        }
    }

    // 记录日志
    if alerts.is_empty() {
        logger::info("天气正常，无异常");
    } else {
        let types: Vec<&str> = alerts.iter().map(|a| a.alert_type.as_str()).collect();
        let unique_types: Vec<&str> = {
            let mut seen = Vec::new();
            for t in &types {
                if !seen.contains(t) {
                    seen.push(t);
                }
            }
            seen
        };
        logger::info(&format!(
            "检测到 {} 条异常: {}",
            alerts.len(),
            unique_types.join(", ")
        ));
        for a in &alerts {
            logger::info(&format!("  {}", a));
        }
    }

    alerts
}

/// 检查天气关键词匹配
fn check_keywords(
    cast: &DayCast,
    label: &str,
    weathers: &[&String; 2],
    keywords: &[&str],
    alert_type: &str,
    icon: &str,
    advice: &str,
    alerts: &mut Vec<WeatherAlert>,
) {
    for (idx, w) in weathers.iter().enumerate() {
        for kw in keywords {
            if w.contains(kw) {
                let period = if idx == 0 { "白天" } else { "夜间" };
                alerts.push(WeatherAlert {
                    alert_type: alert_type.to_string(),
                    icon: icon.to_string(),
                    date: cast.date.clone(),
                    label: label.to_string(),
                    detail: format!("{}({}) {}{}{}", label, cast.short_date(), period, w, advice),
                });
                return; // 每种类型只报一次
            }
        }
    }
}

/// 构建通知标题
pub fn build_notification_title(forecast: &WeatherForecast, alerts: &[WeatherAlert]) -> String {
    let types: Vec<&str> = {
        let mut seen = Vec::new();
        for a in alerts {
            if !seen.contains(&a.alert_type.as_str()) {
                seen.push(a.alert_type.as_str());
            }
        }
        seen
    };
    format!("{}天气提醒 - {}", forecast.city, types.join("/"))
}

/// 构建通知正文
pub fn build_notification_body(forecast: &WeatherForecast, alerts: &[WeatherAlert]) -> String {
    let mut buf = String::new();

    // 告警摘要
    for a in alerts {
        buf.push_str(&a.to_string());
        buf.push('\n');
    }

    buf.push_str("\n--- 未来三天天气 ---\n");

    // 天气概览表
    for (i, c) in forecast.casts.iter().take(3).enumerate() {
        let label = if i < DAY_LABELS.len() {
            DAY_LABELS[i]
        } else {
            ""
        };
        buf.push_str(&format!(
            "{} {}: {}/{} {}~{}°C {}风{}级\n",
            c.short_date(),
            label,
            c.day_weather,
            c.night_weather,
            c.night_temp as i32,
            c.day_temp as i32,
            c.day_wind,
            c.day_power
        ));
    }

    buf.trim().to_string()
}
