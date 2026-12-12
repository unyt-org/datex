use datex_core::runtime::{CustomRuntimeInfo, RuntimeConfig, RuntimeRunner};
use datex_core::values::core_values::endpoint::Endpoint;
use indexmap::IndexMap;

/**
 * test if the DATEX Runtime is initialized correctly
 */
#[tokio::test]
pub async fn init_runtime() {
    RuntimeRunner::new(
        RuntimeConfig::new_with_endpoint(Endpoint::new("@test")),
        IndexMap::default(),
        CustomRuntimeInfo::default(),
    )
    .await
    .run(async |runtime| {
        assert_eq!(*runtime.version(), env!("CARGO_PKG_VERSION"));
    })
    .await;
}
