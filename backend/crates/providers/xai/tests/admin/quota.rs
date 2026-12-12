//! 验证 xAI 管理端公开的额度能力

use super::*;

#[tokio::test]
async fn account_capabilities_advertise_only_xai_oauth_quota_operations() {
    let bundle = provider_xai::initialize(provider_ports()).await.unwrap();
    let provider = bundle.admin.clone();
    let id = ProviderAccountId::new("acct_capabilities").unwrap();
    let oauth = provider.account_capabilities(&id, "oauth");
    assert_eq!(
        oauth,
        gateway_admin::model::accounts::ProviderAccountCapabilities {
            credential_refresh: true,
            reauthorize: true,
            credential_export: true,
            quota: true,
            quota_refresh: true,
            ..Default::default()
        }
    );
    assert_eq!(
        provider.account_capabilities(&id, "unknown"),
        Default::default()
    );
    assert_eq!(
        provider.account_capabilities(&id, "api_key"),
        gateway_admin::model::accounts::ProviderAccountCapabilities {
            credential_export: true,
            ..Default::default()
        }
    );
}

#[tokio::test]
async fn xai_quota_catalog_worker_refreshes_normal_accounts_and_throttles_failed_attempts() {
    for state in [
        QuotaState::unknown(),
        QuotaState::allowed(SystemTime::now()),
    ] {
        let store = MemoryProviderAccountStore::shared();
        let input = create_input("periodic-normal", "subject-periodic-normal");
        seed_input(&store, &input).await.unwrap();
        store
            .apply_quota_access(QuotaAccessChange {
                account_id: input.account_id,
                expected_revision: CredentialRevision::new(1).unwrap(),
                state,
            })
            .await
            .unwrap();
        // 在真实额度服务读取凭据时失败，验证刷新入口并避免访问官方端点
        store.fail_credential_loading();
        let mut bundle = provider_xai::initialize(provider_ports_with(
            store.clone(),
            Arc::new(TestOAuthPending::default()),
        ))
        .await
        .unwrap();
        let registration = take_quota_catalog_worker(&mut bundle);
        let WorkerRunnable::Scheduled { task, .. } = registration.runnable else {
            panic!("scheduled quota worker");
        };
        for expected_reads in [2, 3] {
            let error = task
                .run_cycle(WorkerCycleContext::new(
                    registration.id.clone(),
                    None,
                    CancellationToken::new(),
                ))
                .await
                .expect_err("quota/catalog credential read fails");
            assert_eq!(error.as_safe_str(), "额度或模型目录同步失败");
            // 第一轮额度和目录各读取一次，紧接着的第二轮只允许目录读取
            assert_eq!(store.credential_reads(), expected_reads, "{state:?}");
        }
    }
}

#[tokio::test]
async fn xai_quota_catalog_worker_preserves_exhaustion_and_credential_eligibility() {
    let now = SystemTime::now();
    let old = now - Duration::from_secs(11 * 60);
    let cases = [
        (
            QuotaState::exhausted(
                QuotaEvidence::ProviderDenied,
                old,
                Some(now + Duration::from_secs(60)),
            ),
            true,
            false,
            false,
        ),
        (
            QuotaState::exhausted(
                QuotaEvidence::ProviderDenied,
                old,
                Some(now - Duration::from_secs(60)),
            ),
            true,
            false,
            true,
        ),
        (
            QuotaState::exhausted(QuotaEvidence::ProviderDenied, now, None),
            true,
            false,
            false,
        ),
        (
            QuotaState::exhausted(QuotaEvidence::ProviderDenied, old, None),
            true,
            false,
            true,
        ),
        (QuotaState::allowed(now), true, true, false),
        (QuotaState::allowed(now), false, false, false),
    ];
    for (state, enabled, expired, refresh_due) in cases {
        let store = MemoryProviderAccountStore::shared();
        let mut input = create_input("periodic-eligibility", "subject-periodic-eligibility");
        input.enabled = enabled;
        seed_input(&store, &input).await.unwrap();
        if expired {
            store.set_access_token_expires_at(&input.account_id, now - Duration::from_secs(60));
        }
        store
            .apply_quota_access(QuotaAccessChange {
                account_id: input.account_id,
                expected_revision: CredentialRevision::new(1).unwrap(),
                state,
            })
            .await
            .unwrap();
        store.fail_credential_loading();
        let mut bundle = provider_xai::initialize(provider_ports_with(
            store.clone(),
            Arc::new(TestOAuthPending::default()),
        ))
        .await
        .unwrap();
        let result = run_quota_catalog_cycle(&mut bundle).await;
        assert_eq!(result.is_err(), enabled);
        let expected_reads = usize::from(enabled) + usize::from(refresh_due);
        assert_eq!(store.credential_reads(), expected_reads, "{state:?}");
    }
}
