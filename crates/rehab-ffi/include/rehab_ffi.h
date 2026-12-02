#ifndef REHAB_FFI_H
#define REHAB_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct RehabSourceCounts {
    uint64_t markdown;
    uint64_t html;
} RehabSourceCounts;

enum RehabStatus {
    REHAB_OK = 0,
    REHAB_INVALID_ARGUMENT = 1,
    REHAB_NOT_FOUND = 2,
    REHAB_IO_ERROR = 3
};

/* path is NUL-terminated UTF-8. The caller owns both buffers.
   The counts are written only on success. */
int32_t rehab_count_sources(const char *path, RehabSourceCounts *output);

#ifdef __cplusplus
}
#endif
#endif
