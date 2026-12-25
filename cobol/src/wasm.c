// Connects the COBOL program to WebAssembly.
#include <libcob.h>
#include <stdint.h>

int countCharacters(const uint8_t *input, uint32_t *input_size, uint8_t *output,
                    uint32_t *output_size);

__attribute__((constructor)) static void init(void) { cob_init(0, NULL); }

// Returns the address of the text in the upper 32 bits and its length in the lower 32 bits.
__attribute__((export_name("countCharacters"))) uint64_t
count_characters(const uint8_t *input, uint32_t input_size) {
    static uint8_t output[200];
    uint32_t output_size;
    countCharacters(input, &input_size, output, &output_size);
    return (uint64_t)(uintptr_t)output << 32 | output_size;
}

// The runtime exits when it cannot read the environment, so report an empty one.
int32_t __imported_wasi_snapshot_preview1_environ_sizes_get(int32_t count, int32_t size) {
    *(uint32_t *)count = 0;
    *(uint32_t *)size = 0;
    return 0;
}

// The COBOL runtime refers to these, but WASI has neither.
int system(const char *command) { return -1; }
char *getlogin(void) { return NULL; }
