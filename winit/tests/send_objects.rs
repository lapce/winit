#[allow(dead_code)]
fn needs_send<T: Send + ?Sized>() {}

#[test]
fn event_loop_proxy_send() {
    needs_send::<floem_winit::event_loop::EventLoopProxy>();
}

#[test]
fn window_send() {
    needs_send::<dyn floem_winit::window::Window>();
}

#[test]
fn window_builder_send() {
    needs_send::<floem_winit::window::WindowAttributes>();
}

#[test]
fn ids_send() {
    needs_send::<floem_winit::window::WindowId>();
    needs_send::<floem_winit::event::DeviceId>();
    needs_send::<floem_winit::monitor::MonitorHandle>();
}

#[test]
fn custom_cursor_send() {
    needs_send::<floem_winit::cursor::CustomCursorSource>();
    needs_send::<floem_winit::cursor::CustomCursor>();
}
