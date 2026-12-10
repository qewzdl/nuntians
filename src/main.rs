mod constraints;
mod geometry;
mod identity;
mod notification;

use geometry::Size2D;

use notification::config;

fn main() -> Result<(), String> {
    // ===========================
    // Config
    // ===========================

    let success_icon_path = "assets/success.png";
    let error_icon_path = "assets/error.png";
    let warning_icon_path = "assets/warning.png";
    let info_icon_path = "assets/info.png";

    let duration_settings_bounds = constraints::ValueBounds::new(5000, 0, 60000)?;
    let duration_settings = config::behavior::duration::Settings::new(duration_settings_bounds);

    let size_settings_width_bounds = constraints::ValueBounds::new(480, 100, 800)?;
    let size_settings_width = config::size::width::Settings::new(size_settings_width_bounds);

    let size_settings_height_bounds = constraints::ValueBounds::new(480, 100, 800)?;
    let size_settings_height = config::size::height::Settings::new(size_settings_height_bounds);

    let behavior_settings = config::behavior::Settings::new(duration_settings);

    let size_settings = config::size::Settings::new(size_settings_width, size_settings_height);

    let config = &mut config::Config::new(behavior_settings, size_settings);

    // ===========================
    // Notification initalizations
    // ===========================

    let mut notification_manager = notification::Manager::new();

    let notification_content1 = notification::Content::new(
        String::from("Lorem ipsum dolor sit amet, consectetur adipiscing elit."),
        Some(String::from(
            "Interdum et malesuada fames ac ante ipsum primis in faucibus. Sed a arcu ex.",
        )),
    );
    let notification_content2 = notification::Content::new(
        String::from("Lorem ipsum dolor sit amet, consectetur adipiscing elit."),
        Some(String::from(
            "Interdum et malesuada fames ac ante ipsum primis in faucibus. Sed a arcu ex.",
        )),
    );
    let notification_content3 = notification::Content::new(
        String::from("Lorem ipsum dolor sit amet, consectetur adipiscing elit."),
        Some(String::from(
            "Interdum et malesuada fames ac ante ipsum primis in faucibus. Sed a arcu ex.",
        )),
    );
    let notification_content4 = notification::Content::new(
        String::from("Lorem ipsum dolor sit amet, consectetur adipiscing elit."),
        Some(String::from(
            "Interdum et malesuada fames ac ante ipsum primis in faucibus. Sed a arcu ex.",
        )),
    );

    let notification_behavior = notification::Behavior::new(1000, true, config)?;

    let notification_resources1 =
        notification::Resources::new(Some(String::from(success_icon_path)), None);
    let notification_resources2 = notification::Resources::new(
        Some(String::from(success_icon_path)),
        Some(String::from("Assets/hello.mp3")),
    );
    let notification_resources3 =
        notification::Resources::new(Some(String::from(warning_icon_path)), None);
    let notification_resources4 =
        notification::Resources::new(Some(String::from(info_icon_path)), None);

    let notification1 = notification::Notification::new(
        notification_content1,
        notification_behavior.clone(),
        notification::Kind::Success,
        Some(String::from("AllterNative")),
        notification_resources1,
        config,
    )?;

    let notification2 = notification::Notification::new(
        notification_content2,
        notification_behavior.clone(),
        notification::Kind::Success,
        Some(String::from("AllterNative")),
        notification_resources2,
        config,
    )?;

    let notification3 = notification::Notification::new(
        notification_content3,
        notification_behavior.clone(),
        notification::Kind::Warning,
        Some(String::from("AllterNative")),
        notification_resources3,
        config,
    )?;

    let notification4 = notification::Notification::new(
        notification_content4,
        notification_behavior.clone(),
        notification::Kind::Info,
        Some(String::from("AllterNative")),
        notification_resources4,
        config,
    )?;

    // ===========================
    // Notification usage
    // ===========================

    let n_id1 = notification_manager.add(notification1);
    let n_id2 = notification_manager.add(notification2);
    let n_id3 = notification_manager.add(notification3);
    let n_id4 = notification_manager.add(notification4);

    notification_manager.display_notifications();

    notification_manager
        .notification_mut(n_id1)?
        .behavior
        .set_duration(500, config)?;
    notification_manager
        .notification_mut(n_id1)?
        .set_kind(notification::Kind::Error);
    notification_manager
        .notification_mut(n_id1)?
        .resources
        .set_icon(error_icon_path);
    notification_manager
        .notification_mut(n_id1)?
        .behavior
        .reset_duration(config);
    notification_manager.remove(n_id3)?;

    notification_manager.display_notifications();

    notification_manager.notification(n_id1)?.print();
    notification_manager.notification(n_id2)?.print();

    notification_manager
        .notification_mut(n_id1)?
        .set_source("VS Code");
    notification_manager
        .notification_mut(n_id2)?
        .resources
        .clear_icon();
    notification_manager
        .notification_mut(n_id2)?
        .resources
        .set_sound("assets/sound/message.mp3");

    notification_manager.notification(n_id1)?.print();
    notification_manager.notification(n_id2)?.print();

    notification_manager
        .notification_mut(n_id2)?
        .resources
        .set_icon(success_icon_path);

    notification_manager
        .notification_mut(n_id2)?
        .size
        .set(Size2D::new(200, 300), config)?;
    notification_manager.notification_mut(n_id2)?.clear_source();
    notification_manager
        .notification_mut(n_id2)?
        .resources
        .clear_sound();

    notification_manager.notification(n_id2)?.print();
    notification_manager.notification(n_id4)?.print();

    Ok(())
}
