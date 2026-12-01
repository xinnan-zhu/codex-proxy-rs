//! 验证 Key 编辑保留、取消和完成 Fast 自动恢复计划

use super::*;

#[tokio::test]
async fn fast_reset_edits_preserve_schedule_cancel_expired_rules_and_complete_when_last_enable_removed()
 {
    use gateway_admin::model::client_key_fast_reset::ClientKeyFastResetPlan;
    let store = Arc::new(TestClientKeyStore::default());
    let id = ClientApiKeyId::new("key_reset_edits").unwrap();
    let mut record = store.get_client_key(&id).await.unwrap().unwrap();
    let now = Utc::now();
    let plan = ClientKeyFastResetPlan {
        generation: "edit-plan".into(),
        armed_at: now,
        deadline: now + chrono::Duration::hours(1),
        checked_at: now,
        completed_at: None,
        baselines: vec![],
    };
    record.model_fast_modes =
        serde_json::from_value(serde_json::json!({"openai":{"a":"enabled","b":"disabled"}}))
            .unwrap();
    record.fast_mode_reset = Some(plan.clone());
    *store.record.lock().unwrap() = Some(record.clone());
    let services = crate::use_case::AdminHarness::new()
        .client_keys(store.clone())
        .build()
        .await;
    let update = || UpdateClientKey {
        validity: None,

        peer_sharing: None,

        expected_fast_mode_reset: None,
        reset_fast_mode_on_quota_reset: None,
        fast_mode_reset_update: None,
        model_fast_modes: None,
        request_profile_override_updates: Default::default(),
        id: id.clone(),
        name: "changed name".into(),
        label: None,
        group_ids: vec![],
        limits: RateLimits::unlimited(),
        daily_limit_usd: None,
        weekly_limit_usd: None,
    };
    services
        .client_keys()
        .update(&mutation_context(), update())
        .await
        .unwrap();
    let sent = store.updates.lock().unwrap().last().unwrap().clone();
    assert!(sent.fast_mode_reset_update.is_none());
    assert_eq!(
        store
            .record
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .fast_mode_reset,
        Some(plan.clone())
    );
    let mut expired = plan.clone();
    expired.deadline = now - chrono::Duration::seconds(1);
    store
        .record
        .lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .fast_mode_reset = Some(expired);
    let mut cancel = update();
    cancel.reset_fast_mode_on_quota_reset = Some(false);
    services
        .client_keys()
        .update(&mutation_context(), cancel)
        .await
        .unwrap();
    let sent = store.updates.lock().unwrap().last().unwrap().clone();
    assert_eq!(sent.fast_mode_reset_update, Some(None));
    assert_eq!(
        serde_json::to_value(sent.model_fast_modes.unwrap()).unwrap(),
        serde_json::json!({"openai":{"b":"disabled"}})
    );
    *store.record.lock().unwrap() = Some(record);
    let mut disable_last = update();
    disable_last.model_fast_modes = Some(
        serde_json::from_value(serde_json::json!({"openai":{"a":"disabled","b":"disabled"}}))
            .unwrap(),
    );
    services
        .client_keys()
        .update(&mutation_context(), disable_last)
        .await
        .unwrap();
    let sent = store.updates.lock().unwrap().last().unwrap().clone();
    let completed = sent.fast_mode_reset_update.unwrap().unwrap();
    assert_eq!(completed.deadline, plan.deadline);
    assert!(completed.completed_at.is_some());
}
