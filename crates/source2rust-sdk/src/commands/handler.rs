// Each SDK has its own CommandInfo and player type. Resolve the signature once
// at compile time, including for handlers passed by path from another module.
#[doc(hidden)]
#[macro_export]
macro_rules! __command_handlers {
    ($player:ty) => {
        #[doc(hidden)]
        pub type CommandPlayer = $player;

        #[doc(hidden)]
        #[diagnostic::on_unimplemented(
            message = "expected a synchronous command handler with signature `fn(player, command) -> ()`",
            note = "`ServerOnly` and `ClientAndServer` require the player parameter to be wrapped in `Option`"
        )]
        pub trait CommandHandler<Caller, Argument>: Sized {
            const USAGE: CommandUsage;

            fn call(self, player: Option<$player>, info: CommandInfo<'_>);

            fn dispatch(self, info: CommandInfo<'_>, usage: Option<CommandUsage>, min_args: usize, syntax: &str) {
                if info.validate(usage.unwrap_or(Self::USAGE), min_args, syntax) {
                    self.call(info.caller(), info);
                }
            }
        }

        // Borrow the context and its contents for the same callback lifetime.
        macro_rules! command_argument {
            ($arg:ty, $info:ident => $value:expr) => {
                impl<F> CommandHandler<$player, for<'a> fn($arg)> for F
                where
                    F: for<'a> FnOnce($player, $arg),
                {
                    const USAGE: CommandUsage = CommandUsage::ClientOnly;

                    fn call(self, player: Option<$player>, $info: CommandInfo<'_>) {
                        if let Some(player) = player {
                            self(player, $value);
                        }
                    }
                }

                impl<F> CommandHandler<Option<$player>, for<'a> fn($arg)> for F
                where
                    F: for<'a> FnOnce(Option<$player>, $arg),
                {
                    const USAGE: CommandUsage = CommandUsage::ClientAndServer;

                    fn call(self, player: Option<$player>, $info: CommandInfo<'_>) {
                        self(player, $value);
                    }
                }
            };
        }

        command_argument!(&'a CommandInfo<'a>, info => &info);
        command_argument!(CommandInfo<'a>, info => info);
        command_argument!(&'a CommandArgs<'a>, info => info.arguments());
        command_argument!(CommandArgs<'a>, info => info.into_arguments());
        command_argument!(&'a str, info => info.arguments().full());
    };
}
