import 'dart:async';
import 'dart:io';
import 'package:flutter/material.dart';
import 'package:window_manager/window_manager.dart';
import 'package:launch_at_startup/launch_at_startup.dart';

import 'logger.dart';
import 'weather_service.dart';
import 'alert_checker.dart';
import 'notification_service.dart';
import 'tray_manager.dart';

/// 默认定时检查的小时（24小时制），可通过环境变量 GAODE_SCHEDULE_HOUR 覆盖
const int defaultCheckHour = 18;

void main() async {
  WidgetsFlutterBinding.ensureInitialized();

  // 初始化窗口管理器，启动时隐藏窗口
  await windowManager.ensureInitialized();
  await windowManager.setPreventClose(true);
  await windowManager.setSkipTaskbar(true);
  await windowManager.hide();

  // 初始化日志
  await Logger.init();
  Logger.info('=== 应用启动 ===');

  // 读取环境变量
  final apiKey = Platform.environment['GAODE_KEY'];
  final adcode = Platform.environment['GAODE_ADCODE'];
  final scheduleHourStr = Platform.environment['GAODE_SCHEDULE_HOUR'];
  final checkHour = _parseCheckHour(scheduleHourStr);

  if (apiKey == null || apiKey.isEmpty) {
    Logger.error('环境变量 GAODE_KEY 未设置');
    await NotificationService.init();
    await NotificationService.showError('请设置环境变量 GAODE_KEY 后重新启动');
    exit(1);
  }
  if (adcode == null || adcode.isEmpty) {
    Logger.error('环境变量 GAODE_ADCODE 未设置');
    await NotificationService.init();
    await NotificationService.showError('请设置环境变量 GAODE_ADCODE 后重新启动');
    exit(1);
  }

  Logger.info('配置: GAODE_ADCODE=$adcode, 定时检查=$checkHour:00');

  // 初始化各服务
  await NotificationService.init();

  // 注册开机自启
  launchAtStartup.setup(
    appName: 'WeatherTool',
    appPath: Platform.resolvedExecutable,
  );
  await launchAtStartup.enable();
  Logger.info('已注册开机自启');

  // 创建天气服务
  final weatherService = WeatherService(apiKey: apiKey, adcode: adcode);

  // 天气检查函数
  Future<void> checkWeather() async {
    Logger.info('开始天气检查...');
    try {
      final forecast = await weatherService.fetchWeather();
      final alerts = AlertChecker.check(forecast);

      if (alerts.isEmpty) {
        Logger.info('天气正常，无需提醒');
        await TrayManager.updateTooltip(
          '天气提醒 - ${forecast.city} 天气正常',
        );
      } else {
        final title = AlertChecker.buildNotificationTitle(forecast, alerts);
        final body = AlertChecker.buildNotificationBody(forecast, alerts);
        await NotificationService.show(title: title, body: body);
        await TrayManager.updateTooltip(
          '天气提醒 - ${forecast.city} 有${alerts.length}条异常',
        );
      }
    } catch (e, stackTrace) {
      Logger.error('天气检查失败: $e');
      Logger.error('堆栈: $stackTrace');
      await NotificationService.showError('天气检查失败: $e');
    }
  }

  // 设置托盘回调
  TrayManager.onCheckNow = checkWeather;
  await TrayManager.init();

  // 启动时立即检查一次
  await checkWeather();

  // 启动定时器，每60秒检查一次当前时间
  String? lastCheckDate;
  Timer.periodic(const Duration(seconds: 60), (_) async {
    final now = DateTime.now();
    final today = '${now.year}-${now.month}-${now.day}';

    if (now.hour == checkHour && lastCheckDate != today) {
      lastCheckDate = today;
      Logger.info('定时触发: $today $checkHour:00');
      await checkWeather();
    }
  });

  Logger.info('定时器已启动, 每天 $checkHour:00 检查天气');

  // 运行一个最小化的 Flutter 应用（保持事件循环）
  runApp(const _HiddenApp());
}

/// 一个不可见的 Flutter 应用，仅用于保持事件循环运行
class _HiddenApp extends StatefulWidget {
  const _HiddenApp();

  @override
  State<_HiddenApp> createState() => _HiddenAppState();
}

class _HiddenAppState extends State<_HiddenApp> {
  @override
  void initState() {
    super.initState();
    // 第一帧渲染后再次确保窗口隐藏（兜底）
    WidgetsBinding.instance.addPostFrameCallback((_) async {
      await windowManager.hide();
    });
  }

  @override
  Widget build(BuildContext context) {
    return const MaterialApp(
      debugShowCheckedModeBanner: false,
      home: SizedBox.shrink(),
    );
  }
}

/// 解析 GAODE_SCHEDULE_HOUR 环境变量，返回有效的小时值 (0-23)
int _parseCheckHour(String? value) {
  if (value == null || value.isEmpty) return defaultCheckHour;
  final parsed = int.tryParse(value);
  if (parsed == null || parsed < 0 || parsed > 23) {
    Logger.warn(
      'GAODE_SCHEDULE_HOUR=$value 无效 (需要0-23)，使用默认值 $defaultCheckHour',
    );
    return defaultCheckHour;
  }
  return parsed;
}
