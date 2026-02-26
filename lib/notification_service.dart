import 'package:local_notifier/local_notifier.dart';
import 'logger.dart';

/// Windows 系统通知服务
class NotificationService {
  /// 初始化通知系统
  static Future<void> init() async {
    await localNotifier.setup(
      appName: '天气提醒',
      shortcutPolicy: ShortcutPolicy.requireCreate,
    );
    Logger.info('通知系统初始化完成');
  }

  /// 发送通知
  static Future<void> show({
    required String title,
    required String body,
  }) async {
    // Windows 通知正文有长度限制，如果太长需要截断
    final truncatedBody =
        body.length > 500 ? '${body.substring(0, 497)}...' : body;

    final notification = LocalNotification(
      title: title,
      body: truncatedBody,
    );

    notification.onShow = () {
      Logger.info('系统通知已显示');
    };

    notification.onClose = (_) {
      Logger.info('系统通知已关闭');
    };

    await notification.show();
    Logger.info('已发送系统通知: $title');
  }

  /// 发送错误通知
  static Future<void> showError(String message) async {
    await show(
      title: '天气提醒 - 错误',
      body: message,
    );
  }
}
