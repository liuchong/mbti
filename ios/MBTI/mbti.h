#pragma once

#include <stdint.h>

int32_t mbti_start_server(const char *data_dir);
void mbti_stop_server(void);
int32_t mbti_sync_entitlement(
    const char *provider,
    const char *plan_code,
    const char *product_id,
    const char *receipt_ref,
    int64_t purchased_at,
    int64_t expires_at,
    int32_t auto_renew
);
int32_t mbti_clear_store_entitlement(const char *provider, const char *reason);
