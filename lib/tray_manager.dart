import 'dart:io';
import 'package:system_tray/system_tray.dart';
import 'logger.dart';

/// 系统托盘管理
class TrayManager {
  static final SystemTray _tray = SystemTray();

  /// 回调：立即检查天气
  static Future<void> Function()? onCheckNow;

  /// 根据平台选择图标路径
  static String get _iconPath {
    if (Platform.isWindows) {
      return 'assets/app_icon.ico';
    } else {
      return 'assets/app_icon.png';
    }
  }

  /// 初始化系统托盘
  static Future<void> init() async {
    await _tray.initSystemTray(
      title: '天气提醒',
      iconPath: _iconPath,
      toolTip: '天气提醒工具 - 运行中',
    );

    final menu = Menu();
    await menu.buildFrom([
      MenuItemLabel(
        label: '立即检查',
        onClicked: (_) async {
          Logger.info('用户点击: 立即检查');
          if (onCheckNow != null) {
            await onCheckNow!();
          }
        },
      ),
      MenuItemLabel(
        label: '打开日志文件',
        onClicked: (_) {
          Logger.info('用户点击: 打开日志文件');
          final logPath = Logger.logFilePath;
          if (logPath != null) {
            _openLogFile(logPath);
          }
        },
      ),
      MenuSeparator(),
      MenuItemLabel(
        label: '退出',
        onClicked: (_) {
          Logger.info('用户点击: 退出');
          _tray.destroy();
          exit(0);
        },
      ),
    ]);

    await _tray.setContextMenu(menu);

    // 左键点击也触发菜单
    _tray.registerSystemTrayEventHandler((eventName) {
      if (eventName == kSystemTrayEventClick ||
          eventName == kSystemTrayEventRightClick) {
        _tray.popUpContextMenu();
      }
    });

    Logger.info('系统托盘初始化完成');
  }

  /// 跨平台打开日志文件
  static void _openLogFile(String path) {
    if (Platform.isWindows) {
      Process.run('notepad.exe', [path]);
    } else if (Platform.isLinux) {
      Process.run('xdg-open', [path]);
    } else if (Platform.isMacOS) {
      Process.run('open', [path]);
    }
  }

  /// 更新托盘提示文字
  static Future<void> updateTooltip(String tooltip) async {
    await _tray.setToolTip(tooltip);
  }
}
