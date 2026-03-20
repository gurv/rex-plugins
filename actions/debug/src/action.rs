use extism_pdk::*;
use rex_action_common::enable_tracing;
use rex_pdk::*;

#[host_fn]
extern "ExtismHost" {
    fn host_log(input: Json<HostLogInput>);
    fn exec_command(input: Json<ExecCommandInput>) -> Json<ExecCommandOutput>;
}

#[plugin_fn]
pub fn register_action(Json(_): Json<RegisterActionInput>) -> FnResult<Json<RegisterActionOutput>> {
    enable_tracing();

    Ok(Json(RegisterActionOutput {
        name: "debug".into(),
        description: Some("...".into()),
        plugin_version: env!("CARGO_PKG_VERSION").into(),
    }))
}

#[derive(Args)]
pub struct DebugActionArgs {
    #[arg(long, short = 'm', required = true)]
    pub msg: String,
}

#[plugin_fn]
pub fn execute_action(Json(input): Json<ExecuteActionInput>) -> FnResult<()> {
    let args = parse_args::<DebugActionArgs>(&input.args)?;

    host_log!(stdout, "{}", args.msg);

    Ok(())
}
