use crate::logger;

/// 发送系统通知
pub fn show(title: &str, body: &str) {
    // Windows 通知正文有长度限制，截断
    let truncated_body = if body.len() > 500 {
        format!("{}...", &body[..497])
    } else {
        body.to_string()
    };

    match notify_rust::Notification::new()
        .appname("天气提醒")
        .summary(title)
        .body(&truncated_body)
        .timeout(notify_rust::Timeout::Milliseconds(10000))
        .show()
    {
        Ok(_) => logger::info(&format!("已发送系统通知: {}", title)),
        Err(e) => logger::error(&format!("发送系统通知失败: {}", e)),
    }
}

/// 发送错误通知
pub fn show_error(message: &str) {
    show("天气提醒 - 错误", message);
}
