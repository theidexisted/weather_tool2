import 'dart:io';

/// 日志工具，将日志写入 %TEMP%/weather_tool/weather_tool.log
class Logger {
  static File? _logFile;

  /// 初始化日志文件
  static Future<void> init() async {
    final tempDir = Platform.environment['TEMP'] ??
        Platform.environment['TMP'] ??
        Directory.systemTemp.path;
    final logDir = Directory('$tempDir${Platform.pathSeparator}weather_tool');
    if (!await logDir.exists()) {
      await logDir.create(recursive: true);
    }
    _logFile = File('${logDir.path}${Platform.pathSeparator}weather_tool.log');
    info('日志系统初始化完成, 日志文件: ${_logFile!.path}');
  }

  /// 获取日志文件路径
  static String? get logFilePath => _logFile?.path;

  /// 写入一行日志
  static void _write(String level, String message) {
    final now = DateTime.now();
    final timestamp =
        '${now.year}-${_pad(now.month)}-${_pad(now.day)} '
        '${_pad(now.hour)}:${_pad(now.minute)}:${_pad(now.second)}';
    final line = '[$timestamp] $level  $message\n';

    // 同时输出到控制台和文件
    stdout.write(line);
    _logFile?.writeAsStringSync(line, mode: FileMode.append, flush: true);
  }

  static String _pad(int n) => n.toString().padLeft(2, '0');

  static void info(String message) => _write('INFO', message);
  static void warn(String message) => _write('WARN', message);
  static void error(String message) => _write('ERROR', message);
}
