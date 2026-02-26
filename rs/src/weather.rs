use serde::Deserialize;
use std::time::Duration;

use crate::logger;

const API_BASE: &str = "https://restapi.amap.com/v3/weather/weatherInfo";

/// 高德 API 原始响应
#[derive(Debug, Deserialize)]
struct ApiResponse {
    status: String,
    info: Option<String>,
    forecasts: Option<Vec<ForecastRaw>>,
}

/// 原始预报数据
#[derive(Debug, Deserialize)]
struct ForecastRaw {
    city: String,
    adcode: String,
    province: String,
    reporttime: String,
    casts: Vec<DayCastRaw>,
}

/// 原始单日预报
#[derive(Debug, Deserialize)]
struct DayCastRaw {
    date: String,
    week: String,
    dayweather: String,
    nightweather: String,
    daytemp_float: String,
    nighttemp_float: String,
    daywind: String,
    nightwind: String,
    daypower: String,
    nightpower: String,
}

/// 解析后的单日天气预报
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DayCast {
    pub date: String,
    pub week: String,
    pub day_weather: String,
    pub night_weather: String,
    pub day_temp: f64,
    pub night_temp: f64,
    pub day_wind: String,
    pub night_wind: String,
    pub day_power: String,
    pub night_power: String,
}

impl DayCast {
    fn from_raw(raw: &DayCastRaw) -> Self {
        Self {
            date: raw.date.clone(),
            week: raw.week.clone(),
            day_weather: raw.dayweather.clone(),
            night_weather: raw.nightweather.clone(),
            day_temp: raw.daytemp_float.parse().unwrap_or(0.0),
            night_temp: raw.nighttemp_float.parse().unwrap_or(0.0),
            day_wind: raw.daywind.clone(),
            night_wind: raw.nightwind.clone(),
            day_power: raw.daypower.clone(),
            night_power: raw.nightpower.clone(),
        }
    }

    /// 日期的 MM-DD 格式
    pub fn short_date(&self) -> &str {
        if self.date.len() >= 10 {
            &self.date[5..]
        } else {
            &self.date
        }
    }

    /// 解析风力字符串，返回最大风力等级
    /// 高德返回格式可能是 "1-3" 或 "4" 或 "≤3"
    fn parse_power(s: &str) -> i32 {
        let cleaned = s.replace('≤', "");
        if cleaned.contains('-') {
            cleaned
                .split('-')
                .filter_map(|p| p.trim().parse::<i32>().ok())
                .max()
                .unwrap_or(0)
        } else {
            cleaned.trim().parse().unwrap_or(0)
        }
    }

    pub fn max_day_wind_power(&self) -> i32 {
        Self::parse_power(&self.day_power)
    }

    pub fn max_night_wind_power(&self) -> i32 {
        Self::parse_power(&self.night_power)
    }

    pub fn max_power(&self) -> i32 {
        self.max_day_wind_power().max(self.max_night_wind_power())
    }
}

/// 天气预报数据
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct WeatherForecast {
    pub city: String,
    pub adcode: String,
    pub province: String,
    pub report_time: String,
    pub casts: Vec<DayCast>,
}

/// 获取天气预报
pub fn fetch_weather(api_key: &str, adcode: &str) -> Result<WeatherForecast, String> {
    let url = format!(
        "{}?city={}&extensions=all&key={}",
        API_BASE, adcode, api_key
    );

    logger::info(&format!("正在请求高德天气 API: city={}", adcode));

    let client = reqwest::blocking::Client::new();
    let response = client
        .get(&url)
        .timeout(Duration::from_secs(10))
        .send()
        .map_err(|e| format!("高德 API 请求失败: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("高德 API 返回 HTTP {}", response.status()));
    }

    let data: ApiResponse = response
        .json()
        .map_err(|e| format!("解析 API 响应失败: {}", e))?;

    if data.status != "1" {
        let info = data.info.unwrap_or_else(|| "unknown error".to_string());
        return Err(format!("高德 API 返回错误: {}", info));
    }

    let forecasts = data.forecasts.ok_or("高德 API 返回空的 forecasts")?;

    if forecasts.is_empty() {
        return Err("高德 API 返回空的 forecasts".to_string());
    }

    let raw = &forecasts[0];
    let forecast = WeatherForecast {
        city: raw.city.clone(),
        adcode: raw.adcode.clone(),
        province: raw.province.clone(),
        report_time: raw.reporttime.clone(),
        casts: raw.casts.iter().map(DayCast::from_raw).collect(),
    };

    logger::info(&format!(
        "API 返回: {}, 更新时间 {}, {} 天预报",
        forecast.city,
        forecast.report_time,
        forecast.casts.len()
    ));

    Ok(forecast)
}
