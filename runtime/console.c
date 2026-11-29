#include <errno.h>
#include <stdint.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#include <windows.h>
#endif

typedef struct {
    uint64_t references;
    uint64_t length;
    unsigned char bytes[];
} NironText;

extern void niron_entry(void);

static void print_line(const unsigned char *bytes, size_t length) {
#ifdef _WIN32
    HANDLE output = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD mode, written;
    if (GetConsoleMode(output, &mode)) {
        if (length) {
            if (length > INT32_MAX) {
                fputs("Niron runtime error [R003]: text exceeds the console limit\n", stderr);
                exit(1);
            }
            int count = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, (const char *)bytes, (int)length, NULL, 0);
            wchar_t *wide = count ? malloc((size_t)count * sizeof(*wide)) : NULL;
            if (!wide || !MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, (const char *)bytes, (int)length, wide, count)) {
                free(wide);
                fputs("Niron runtime error [R003]: could not encode console output\n", stderr);
                exit(1);
            }
            int position = 0;
            while (position < count) {
                int chunk = count - position;
                if (chunk > 4096) {
                    chunk = 4096;
                    wchar_t end = wide[position + chunk - 1];
                    if (end >= 0xd800 && end <= 0xdbff) --chunk;
                }
                if (!WriteConsoleW(output, wide + position, (DWORD)chunk, &written, NULL) || !written) {
                    free(wide);
                    exit(1);
                }
                position += (int)written;
            }
            free(wide);
        }
        if (!WriteConsoleW(output, L"\r\n", 2, &written, NULL) || written != 2) exit(1);
        return;
    }
#endif
    if (fwrite(bytes, 1, length, stdout) != length || fputc('\n', stdout) == EOF || fflush(stdout) != 0) {
        exit(1);
    }
}

void niron_print_integer(int64_t value) {
    unsigned char buffer[20];
    size_t position = sizeof(buffer);
    uint64_t magnitude = value < 0 ? UINT64_C(0) - (uint64_t)value : (uint64_t)value;
    do {
        buffer[--position] = (unsigned char)('0' + magnitude % 10);
        magnitude /= 10;
    } while (magnitude);
    if (value < 0) buffer[--position] = '-';
    print_line(buffer + position, sizeof(buffer) - position);
}

void niron_print_boolean(int64_t value) {
    const char *text = value ? "true" : "false";
    print_line((const unsigned char *)text, strlen(text));
}

void niron_print_text(const NironText *text) {
    print_line(text->bytes, (size_t)text->length);
}

int64_t niron_text_equals(const NironText *left, const NironText *right) {
    return left->length == right->length && !memcmp(left->bytes, right->bytes, (size_t)left->length);
}

static _Noreturn void allocation_failed(void) {
    fputs("Niron runtime error [R004]: allocation failed or size limit exceeded\n", stderr);
    exit(1);
}

void niron_text_retain(NironText *text) {
    if (!text->references) return;
    if (text->references == UINT64_MAX) allocation_failed();
    ++text->references;
}

void niron_text_drop(NironText *text) {
    if (text && text->references && --text->references == 0) free(text);
}

NironText *niron_text_concat(const NironText *left, const NironText *right) {
    if (left->length > INT64_MAX - right->length) allocation_failed();
    uint64_t length = left->length + right->length;
    if (length > SIZE_MAX - sizeof(NironText)) allocation_failed();
    NironText *text = malloc(sizeof(*text) + (size_t)length);
    if (!text) allocation_failed();
    text->references = 1;
    text->length = length;
    memcpy(text->bytes, left->bytes, (size_t)left->length);
    memcpy(text->bytes + left->length, right->bytes, (size_t)right->length);
    return text;
}

int64_t niron_text_length(const NironText *text) {
    int64_t length = 0;
    // Text is UTF-8. Each code point starts with a byte other than a continuation byte.
    for (uint64_t i = 0; i < text->length; ++i)
        if ((text->bytes[i] & 0xc0) != 0x80) ++length;
    return length;
}

int64_t niron_text_bytes(const NironText *text) {
    return (int64_t)text->length;
}

#ifdef NIRON_PORTABLE_WINDOWS
/* UCRT exposes the common formatting entry point, not the legacy
 * _snprintf wrapper. Match the standard snprintf option used by UCRT. */
__declspec(dllimport) int __cdecl __stdio_common_vsprintf(
    unsigned long long options, char *buffer, size_t count,
    const char *format, _locale_t locale, va_list args);

static int niron_snprintf(char *buffer, size_t count, const char *format, ...) {
    va_list args;
    va_start(args, format);
    int result = __stdio_common_vsprintf(2ULL, buffer, count, format, NULL, args);
    va_end(args);
    return result;
}
#else
#define niron_snprintf snprintf
#endif

void niron_print_float(double value) {
    char bytes[64];
    int length = niron_snprintf(bytes, sizeof(bytes), "%.17g", value);
    if (length < 0 || (size_t)length >= sizeof(bytes)) exit(1);
    print_line((const unsigned char *)bytes, (size_t)length);
}

int64_t niron_float_to_integer(double value) {
    // The upper bound is exclusive: INT64_MAX rounds up to 2^63 as binary64.
    // Negating the range predicate also rejects NaN and both infinities.
    if (!(value >= -9223372036854775808.0 && value < 9223372036854775808.0)) {
        fputs("Niron runtime error [R009]: Float64 cannot be converted to Integer\n", stderr);
        exit(1);
    }
    return (int64_t)value;
}

void niron_assert(int64_t condition) {
    if (condition) return;
    fputs("Niron runtime error [R007]: assertion failed\n", stderr);
    exit(1);
}

typedef struct {
    size_t length;
    size_t capacity;
    int64_t *values;
} NironIntList;

NironIntList *niron_list_new(void) {
    NironIntList *list = malloc(sizeof(*list));
    if (!list) allocation_failed();
    list->length = list->capacity = 0;
    list->values = NULL;
    return list;
}

void niron_list_drop(NironIntList *list) {
    if (!list) return;
    free(list->values);
    free(list);
}

void niron_list_push(NironIntList *list, int64_t value) {
    if (list->length == list->capacity) {
        if (list->capacity > SIZE_MAX / sizeof(*list->values) / 2) allocation_failed();
        size_t capacity = list->capacity ? list->capacity * 2 : 8;
        int64_t *values = realloc(list->values, capacity * sizeof(*values));
        if (!values) allocation_failed();
        list->capacity = capacity;
        list->values = values;
    }
    list->values[list->length++] = value;
}

static _Noreturn void list_index_error(void) {
    fputs("Niron runtime error [R008]: IntList index out of bounds\n", stderr);
    exit(1);
}

int64_t niron_list_pop(NironIntList *list) {
    if (!list->length) list_index_error();
    return list->values[--list->length];
}

int64_t niron_list_get(const NironIntList *list, int64_t index) {
    if (index < 0 || (uint64_t)index >= list->length) list_index_error();
    return list->values[index];
}

void niron_list_set(NironIntList *list, int64_t index, int64_t value) {
    if (index < 0 || (uint64_t)index >= list->length) list_index_error();
    list->values[index] = value;
}

int64_t niron_list_length(const NironIntList *list) {
    return (int64_t)list->length;
}

/* A local owner of a growable byte stack. Chunks avoid a fixed tape size or
 * integer-sized total count. No pointer is exposed to Niron source code. */
typedef struct NironBufferChunk {
    struct NironBufferChunk *previous;
    size_t used;
    unsigned char bytes[256];
} NironBufferChunk;

typedef struct {
    NironBufferChunk *top;
} NironBuffer;

NironBuffer *niron_buffer_new(void) {
    NironBuffer *buffer = malloc(sizeof(*buffer));
    if (!buffer) allocation_failed();
    buffer->top = NULL;
    return buffer;
}

void niron_buffer_push(NironBuffer *buffer, int64_t value) {
    if (value < 0 || value > 255) {
        fputs("Niron runtime error [R006]: buffer byte must be between 0 and 255\n", stderr);
        exit(1);
    }
    NironBufferChunk *chunk = buffer->top;
    if (!chunk || chunk->used == sizeof(chunk->bytes)) {
        NironBufferChunk *next = malloc(sizeof(*next));
        if (!next) allocation_failed();
        next->previous = chunk;
        next->used = 0;
        buffer->top = next;
        chunk = next;
    }
    chunk->bytes[chunk->used++] = (unsigned char)value;
}

int64_t niron_buffer_pop(NironBuffer *buffer) {
    NironBufferChunk *chunk = buffer->top;
    if (!chunk) {
        fputs("Niron runtime error [R005]: cannot pop an empty buffer\n", stderr);
        exit(1);
    }
    int64_t value = chunk->bytes[--chunk->used];
    if (!chunk->used) {
        buffer->top = chunk->previous;
        free(chunk);
    }
    return value;
}

int64_t niron_buffer_empty(const NironBuffer *buffer) {
    return buffer->top == NULL;
}

static void free_buffer_chunks(NironBufferChunk *chunk) {
    while (chunk) {
        NironBufferChunk *previous = chunk->previous;
        free(chunk);
        chunk = previous;
    }
}

int64_t niron_buffer_length(const NironBuffer *buffer) {
    int64_t count = 0;
    for (const NironBufferChunk *chunk = buffer->top; chunk; chunk = chunk->previous)
        count += (int64_t)chunk->used;
    return count;
}

void niron_buffer_drop(NironBuffer *buffer) {
    if (!buffer) return;
    free_buffer_chunks(buffer->top);
    free(buffer);
}

// Keep the discriminants in sync with the compiler's FileStatus.
typedef enum {
    FILE_OK = 0,
    FILE_NOT_FOUND = 1,
    FILE_PERMISSION_DENIED = 2,
    FILE_INVALID_PATH = 3,
    FILE_IO_ERROR = 4
} NironFileStatus;

void niron_print_file_status(int64_t status) {
    static const char *names[] = { "ok", "not_found", "permission_denied", "invalid_path", "io_error" };
    const char *name = names[status];
    print_line((const unsigned char *)name, strlen(name));
}

static NironFileStatus open_error(int error) {
    switch (error) {
        case ENOENT:
        case ENOTDIR: return FILE_NOT_FOUND;
        case EACCES:
        case EPERM:
        case EROFS: return FILE_PERMISSION_DENIED;
        case EINVAL:
        case ENAMETOOLONG: return FILE_INVALID_PATH;
        default: return FILE_IO_ERROR;
    }
}

static FILE *open_binary(const NironText *path, int write, NironFileStatus *status) {
    uint64_t length = path->length;
    if (!length || length >= INT32_MAX || memchr(path->bytes, 0, (size_t)length)) {
        *status = FILE_INVALID_PATH;
        return NULL;
    }

#ifdef _WIN32
    int units = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                                   (const char *)path->bytes, (int)length, NULL, 0);
    if (!units) {
        *status = FILE_INVALID_PATH;
        return NULL;
    }
    wchar_t *name = malloc(((size_t)units + 1) * sizeof(*name));
    if (!name) {
        *status = FILE_IO_ERROR;
        return NULL;
    }
    if (!MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS,
                             (const char *)path->bytes, (int)length, name, units)) {
        free(name);
        *status = FILE_INVALID_PATH;
        return NULL;
    }
    name[units] = L'\0';
    FILE *file = _wfopen(name, write ? L"wb" : L"rb");
#else
    char *name = malloc((size_t)length + 1);
    if (!name) {
        *status = FILE_IO_ERROR;
        return NULL;
    }
    memcpy(name, path->bytes, (size_t)length);
    name[length] = '\0';
    FILE *file = fopen(name, write ? "wb" : "rb");
#endif
    *status = file ? FILE_OK : open_error(errno);
    free(name);
    return file;
}

int64_t niron_file_read(const NironText *path, NironBuffer *buffer) {
    NironFileStatus status;
    FILE *file = open_binary(path, 0, &status);
    if (!file) return status;

    // Keep partial reads separate so the destination is unchanged on failure.
    NironBufferChunk *top = NULL;
    NironBufferChunk *bottom = NULL;
    unsigned char bytes[sizeof(top->bytes)];
    size_t size;
    while ((size = fread(bytes, 1, sizeof(bytes), file)) != 0) {
        NironBufferChunk *chunk = malloc(sizeof(*chunk));
        if (!chunk) {
            status = FILE_IO_ERROR;
            break;
        }
        chunk->previous = top;
        chunk->used = size;
        memcpy(chunk->bytes, bytes, size);
        if (!bottom) bottom = chunk;
        top = chunk;
    }
    if (ferror(file)) status = FILE_IO_ERROR;
    if (fclose(file)) status = FILE_IO_ERROR;

    if (status != FILE_OK) {
        free_buffer_chunks(top);
    } else if (bottom) {
        bottom->previous = buffer->top;
        buffer->top = top;
    }
    return status;
}

static NironBufferChunk *reverse_chunks(NironBufferChunk *chunk) {
    NironBufferChunk *reversed = NULL;
    while (chunk) {
        NironBufferChunk *next = chunk->previous;
        chunk->previous = reversed;
        reversed = chunk;
        chunk = next;
    }
    return reversed;
}

int64_t niron_file_write(const NironText *path, NironBuffer *buffer) {
    NironFileStatus status;
    FILE *file = open_binary(path, 1, &status);
    if (!file) return status;

    // Traverse in insertion order and restore the stack even after a write error.
    buffer->top = reverse_chunks(buffer->top);
    for (NironBufferChunk *chunk = buffer->top; chunk; chunk = chunk->previous) {
        if (fwrite(chunk->bytes, 1, chunk->used, file) != chunk->used) {
            status = FILE_IO_ERROR;
            break;
        }
    }
    buffer->top = reverse_chunks(buffer->top);
    if (fclose(file)) status = FILE_IO_ERROR;
    return status;
}

static _Noreturn void overflow(void) {
    fputs("Niron runtime error [R001]: integer overflow\n", stderr);
    exit(1);
}

static void check_divisor(int64_t left, int64_t right) {
    if (right == 0) {
        fputs("Niron runtime error [R002]: division by zero\n", stderr);
        exit(1);
    }
    if (left == INT64_MIN && right == -1) overflow();
}

int64_t niron_add(int64_t left, int64_t right) {
    int64_t result;
    if (__builtin_add_overflow(left, right, &result)) overflow();
    return result;
}

int64_t niron_sub(int64_t left, int64_t right) {
    int64_t result;
    if (__builtin_sub_overflow(left, right, &result)) overflow();
    return result;
}

int64_t niron_mul(int64_t left, int64_t right) {
    int64_t result;
    if (__builtin_mul_overflow(left, right, &result)) overflow();
    return result;
}

int64_t niron_div(int64_t left, int64_t right) {
    check_divisor(left, right);
    return left / right;
}

int64_t niron_rem(int64_t left, int64_t right) {
    check_divisor(left, right);
    return left % right;
}

int64_t niron_neg(int64_t value) {
    return niron_sub(0, value);
}

#ifdef NIRON_PORTABLE_WINDOWS
void niron_start(void) {
#else
int main(void) {
#endif
#ifdef _WIN32
    _setmode(_fileno(stdout), _O_BINARY);
#endif
    niron_entry();
#ifdef NIRON_PORTABLE_WINDOWS
    exit(0);
#else
    return 0;
#endif
}
