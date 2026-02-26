import 'dart:convert';
import 'dart:io';
import 'package:http/http.dart' as http;
import 'logger.dart';

/// 单日天气预报数据
class DayCast {
  final String date;
  final String week;
  final String dayWeather;
  final String nightWeather;
  final double dayTemp;
  final double nightTemp;
  final String dayWind;
  final String nightWind;
  final String dayPower;
  final String nightPower;

  DayCast({
    required this.date,
    required this.week,
    required this.dayWeather,
    required this.nightWeather,
    required this.dayTemp,
    required this.nightTemp,
    required this.dayWind,
    required this.nightWind,
    required this.dayPower,
    required this.nightPower,
  });

  factory DayCast.fromJson(Map<String, dynamic> json) {
    return DayCast(
      date: json['date'] as String,
      week: json['week'] as String,
      dayWeather: json['dayweather'] as String,
      nightWeather: json['nightweather'] as String,
      dayTemp: double.parse(json['daytemp_float'] as String),
      nightTemp: double.parse(json['nighttemp_float'] as String),
      dayWind: json['daywind'] as String,
      nightWind: json['nightwind'] as String,
      dayPower: json['daypower'] as String,
      nightPower: json['nightpower'] as String,
    );
  }

  /// 解析风力字符串，返回最大风力等级
  /// 高德返回格式可能是 "1-3" 或 "4" 或 "≤3"
  int get maxWindPower {
    final cleaned = dayPower.replaceAll('≤', '');
    return _parsePower(cleaned);
  }

  int get maxNightWindPower {
    final cleaned = nightPower.replaceAll('≤', '');
    return _parsePower(cleaned);
  }

  int get maxPower {
    final d = maxWindPower;
    final n = maxNightWindPower;
    return d > n ? d : n;
  }

  static int _parsePower(String s) {
    if (s.contains('-')) {
      final parts = s.split('-');
      return parts.map((p) => int.tryParse(p.trim()) ?? 0).reduce((a, b) => a > b ? a : b);
    }
    return int.tryParse(s.trim()) ?? 0;
  }

  /// 日期的 MM-DD 格式
  String get shortDate {
    if (date.length >= 10) {
      return date.substring(5); // "2026-02-25" -> "02-25"
    }
    return date;
  }
}

/// 天气预报数据
class WeatherForecast {
  final String city;
  final String adcode;
  final String province;
  final String reportTime;
  final List<DayCast> casts;

  WeatherForecast({
    required this.city,
    required this.adcode,
    required this.province,
    required this.reportTime,
    required this.casts,
  });

  factory WeatherForecast.fromJson(Map<String, dynamic> json) {
    final castList = (json['casts'] as List)
        .map((c) => DayCast.fromJson(c as Map<String, dynamic>))
        .toList();
    return WeatherForecast(
      city: json['city'] as String,
      adcode: json['adcode'] as String,
      province: json['province'] as String,
      reportTime: json['reporttime'] as String,
      casts: castList,
    );
  }
}

/// 天气服务，负责调用高德地图 API
class WeatherService {
  final String apiKey;
  final String adcode;

  WeatherService({required this.apiKey, required this.adcode});

  /// 获取天气预报
  Future<WeatherForecast> fetchWeather() async {
    final uri = Uri.parse(
      'https://restapi.amap.com/v3/weather/weatherInfo'
      '?city=$adcode&extensions=all&key=$apiKey',
    );

    Logger.info('正在请求高德天气 API: city=$adcode');

    final response = await http.get(uri).timeout(
      const Duration(seconds: 10),
      onTimeout: () {
        throw HttpException('高德 API 请求超时 (10s)');
      },
    );

    if (response.statusCode != 200) {
      throw HttpException('高德 API 返回 HTTP ${response.statusCode}');
    }

    final data = jsonDecode(response.body) as Map<String, dynamic>;

    if (data['status'] != '1') {
      final info = data['info'] ?? 'unknown error';
      throw Exception('高德 API 返回错误: $info');
    }

    final forecasts = data['forecasts'] as List;
    if (forecasts.isEmpty) {
      throw Exception('高德 API 返回空的 forecasts');
    }

    final forecast =
        WeatherForecast.fromJson(forecasts[0] as Map<String, dynamic>);

    Logger.info(
      'API 返回: ${forecast.city}, 更新时间 ${forecast.reportTime}, '
      '${forecast.casts.length} 天预报',
    );

    return forecast;
  }
}
