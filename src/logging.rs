macro_rules! create_logger {
    ($log_name:ident, $feature:literal) => {
        create_logger!(@definer $log_name, $feature, $);
    };
    (@definer $log_name:ident, $feature:literal, $d:tt) => {
        macro_rules! $log_name {
            ($d level:ident, $d ($d arg:tt)*) => {{
                #[cfg(feature = $feature)]
                {
                    ::bevy::log::$d level!($d ($d arg)*);
                }
            }};
        }
    };
}

pub(crate) use create_logger;
