import 'weather_service.dart';
import 'logger.dart';

/// 天气阈值常量
const int tempThreshold = 8; // 大幅升降温温差阈值 (°C)
const int coldThreshold = 8; // 寒潮气温阈值 (°C)，最低温低于此值触发
const int heatThreshold = 35; // 高温阈值 (°C)，最高温高于此值触发
const int windThreshold = 4; // 大风阈值（级），风力达到此值触发

/// 恶劣天气关键词
const List<String> rainKeywords = ['中雨', '大雨', '暴雨', '大暴雨', '特大暴雨'];
const List<String> snowKeywords = ['小雪', '中雪', '大雪', '暴雪', '雨夹雪'];
const List<String> stormKeywords = ['雷阵雨', '冰雹'];

/// 日期标签
const List<String> dayLabels = ['今天', '明天', '后天', '大后天'];

/// 天气告警
class WeatherAlert {
  final String type;
  final String icon;
  final String date;
  final String label;
  final String detail;

  WeatherAlert({
    required this.type,
    required this.icon,
    required this.date,
    required this.label,
    required this.detail,
  });

  @override
  String toString() => '$icon $detail';
}

/// 异常天气检测器
class AlertChecker {
  /// 检测异常天气，返回告警列表
  static List<WeatherAlert> check(WeatherForecast forecast) {
    final casts = forecast.casts;
    final alerts = <WeatherAlert>[];

    if (casts.isEmpty) return alerts;

    // 今天的最高温，用于判断大幅升降温
    final todayHigh = casts[0].dayTemp;

    // 只检测明天和后天 (index 1, 2)
    for (var i = 1; i < 3 && i < casts.length; i++) {
      final cast = casts[i];
      final label = i < dayLabels.length ? dayLabels[i] : '第${i + 1}天';
      final weathers = [cast.dayWeather, cast.nightWeather];

      // 大幅升降温（与今天对比）
      final tempDiff = cast.dayTemp - todayHigh;
      if (tempDiff.abs() >= tempThreshold) {
        final direction = tempDiff > 0 ? '升温' : '降温';
        alerts.add(WeatherAlert(
          type: '大幅升降温',
          icon: '🌡️',
          date: cast.date,
          label: label,
          detail: '$label(${cast.shortDate}) 最高温${cast.dayTemp.toInt()}°C，'
              '较今天$direction${tempDiff.abs().toInt()}°C',
        ));
      }

      // 中雨及以上
      var rainFound = false;
      for (final w in weathers) {
        if (rainFound) break;
        for (final kw in rainKeywords) {
          if (w.contains(kw)) {
            final period = w == cast.dayWeather ? '白天' : '夜间';
            alerts.add(WeatherAlert(
              type: '强降雨',
              icon: '🌧️',
              date: cast.date,
              label: label,
              detail: '$label(${cast.shortDate}) $period$w'
                  ' — 提醒关窗、备伞、减少出门',
            ));
            rainFound = true;
            break;
          }
        }
      }

      // 雪
      var snowFound = false;
      for (final w in weathers) {
        if (snowFound) break;
        for (final kw in snowKeywords) {
          if (w.contains(kw)) {
            final period = w == cast.dayWeather ? '白天' : '夜间';
            alerts.add(WeatherAlert(
              type: '降雪',
              icon: '❄️',
              date: cast.date,
              label: label,
              detail: '$label(${cast.shortDate}) $period$w'
                  ' — 注意防寒保暖、路面湿滑小心出行',
            ));
            snowFound = true;
            break;
          }
        }
      }

      // 雷暴/冰雹
      var stormFound = false;
      for (final w in weathers) {
        if (stormFound) break;
        for (final kw in stormKeywords) {
          if (w.contains(kw)) {
            final period = w == cast.dayWeather ? '白天' : '夜间';
            alerts.add(WeatherAlert(
              type: '雷暴/冰雹',
              icon: '⛈️',
              date: cast.date,
              label: label,
              detail: '$label(${cast.shortDate}) $period$w'
                  ' — 避免出门、远离窗户',
            ));
            stormFound = true;
            break;
          }
        }
      }

      // 大风
      final maxPower = cast.maxPower;
      if (maxPower >= windThreshold) {
        alerts.add(WeatherAlert(
          type: '大风',
          icon: '🌬️',
          date: cast.date,
          label: label,
          detail: '$label(${cast.shortDate}) 风力${maxPower}级'
              ' — 提醒关好门窗',
        ));
      }

      // 高温
      if (cast.dayTemp >= heatThreshold) {
        alerts.add(WeatherAlert(
          type: '高温',
          icon: '🔥',
          date: cast.date,
          label: label,
          detail: '$label(${cast.shortDate}) 最高温${cast.dayTemp.toInt()}°C'
              ' — 注意防暑降温、减少户外活动',
        ));
      }

      // 寒潮
      if (cast.nightTemp <= coldThreshold) {
        alerts.add(WeatherAlert(
          type: '寒潮',
          icon: '🥶',
          date: cast.date,
          label: label,
          detail: '$label(${cast.shortDate}) 最低温${cast.nightTemp.toInt()}°C'
              ' — 提醒添衣保暖',
        ));
      }
    }

    // 记录日志
    if (alerts.isEmpty) {
      Logger.info('天气正常，无异常');
    } else {
      final types = alerts.map((a) => a.type).toSet().join(', ');
      Logger.info('检测到 ${alerts.length} 条异常: $types');
      for (final a in alerts) {
        Logger.info('  $a');
      }
    }

    return alerts;
  }

  /// 构建通知正文（纯文本，用于 Windows 通知）
  static String buildNotificationBody(
    WeatherForecast forecast,
    List<WeatherAlert> alerts,
  ) {
    final buffer = StringBuffer();

    // 告警摘要
    for (final a in alerts) {
      buffer.writeln(a.toString());
    }

    buffer.writeln();
    buffer.writeln('--- 未来三天天气 ---');

    // 天气概览表
    for (var i = 0; i < 3 && i < forecast.casts.length; i++) {
      final c = forecast.casts[i];
      final label = i < dayLabels.length ? dayLabels[i] : '';
      buffer.writeln(
        '${c.shortDate} $label: '
        '${c.dayWeather}/${c.nightWeather} '
        '${c.nightTemp.toInt()}~${c.dayTemp.toInt()}°C '
        '${c.dayWind}风${c.dayPower}级',
      );
    }

    return buffer.toString().trim();
  }

  /// 构建通知标题
  static String buildNotificationTitle(
    WeatherForecast forecast,
    List<WeatherAlert> alerts,
  ) {
    final types = alerts.map((a) => a.type).toSet().join('/');
    return '${forecast.city}天气提醒 - $types';
  }
}
