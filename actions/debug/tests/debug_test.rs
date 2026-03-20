use rex_pdk_test_utils::{ExecuteActionInput, create_empty_rex_sandbox};

mod debug_action {
    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    #[should_panic(expected = "the following required arguments were not provided")]
    async fn errors_if_no_args() {
        let sandbox = create_empty_rex_sandbox();
        let plugin = sandbox.create_action("test").await;

        plugin
            .execute_action(ExecuteActionInput::default())
            .await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn debug_message() {
        let sandbox = create_empty_rex_sandbox();
        let plugin = sandbox.create_action("test").await;

        plugin
            .execute_action(ExecuteActionInput {
                args: vec![
                    "--msg".into(),
                    "Hello".into(),
                ],
                ..Default::default()
            })
            .await;
    }
}
