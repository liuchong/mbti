#pragma once

#include <stdint.h>

int32_t mbti_start_server(const char *data_dir, const char *cloud_base_url);
void mbti_stop_server(void);
int32_t mbti_sync_now(void);
int32_t mbti_has_cloud_session(void);
int32_t mbti_clear_cloud_session(void);
int32_t mbti_submit_apple_tx(const char *jws);
