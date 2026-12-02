use java_locator::locate_file;
use std::env;
use std::fs;

#[test]
fn locate_file_with_dot_javahome_returns_dot() {
    let original_dir = env::current_dir().unwrap();
    let temp_home = env::temp_dir().join(format!("java_locator_dot_{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_home);
    fs::create_dir_all(&temp_home).unwrap();
    fs::write(temp_home.join("release"), b"JAVA_VERSION=\"21\"").unwrap();

    env::set_current_dir(&temp_home).unwrap();
    env::set_var("JAVA_HOME", ".");
    let located = locate_file("release");
    env::set_current_dir(&original_dir).unwrap();
    let _ = fs::remove_dir_all(&temp_home);

    assert_eq!(located.unwrap(), ".");
}
