#[macro_export]
macro_rules! create_cases {
    (match $node:expr, $in_task:ident, $field:expr, $($name:expr => $($inner:tt)>+),+$(,)?) => {
        match $node {
            $(
            $name => {
                inner_case!($field, $in_task, $($inner)+)
            },
            )+
            _ => {}
        }
    }
}

#[macro_export]
macro_rules! inner_case {
    ($field:expr, $task:expr, none) => {
        field = None
    };
    ($field:expr, $task:expr, task none) => {
        if $task {
            $field = None
        }
    };
    ($field:expr, $task:expr, task $en:tt) => {
        if $task {
            $field = Some($en)
        }
    };
    ($field:expr, $task:expr, $en:block) => {
        $en
    };

}