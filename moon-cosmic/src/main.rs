mod moon_applet;
mod view;



fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<moon_applet::MoonApplet>(())
}   