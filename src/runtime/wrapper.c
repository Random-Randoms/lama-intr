#include <stddef.h>
#include <stdint.h>
#include <stdalign.h>
#include <stdio.h>

/// Global area pointers
volatile void* __start_custom_data;
volatile void* __stop_custom_data;

void set_global_area(void* start, void* stop) {
    __start_custom_data = start;
    __stop_custom_data = stop;
}

/// Operand stack (with Lama gc awareness)
///
/// Grows backwards, because runtime implementation is aware of it
#define MAX_OPNDS (1 << 18)

static alignas(16) int64_t op_stack[MAX_OPNDS];

extern size_t __gc_stack_top;
extern size_t __gc_stack_bottom;

#define OSTOP (int64_t*)__gc_stack_top
#define OSBOT (int64_t*)__gc_stack_bottom

void dump() {
    // int64_t* it = OSTOP + 1;
    // printf("stack: from %lx to %lx\n", __gc_stack_top + sizeof(size_t), __gc_stack_bottom);
    // while (it < OSBOT){
    //     if (*it & 1) {
    //         printf("Int(%ld) ", (*it - 1) / 2);
    //     } else {
    //         if (*it == 0) {
    //             printf("null ");
    //         } else {
    //             printf("0x%lx ", *it);
    //         }
    //     }
    //     ++it;
    // }
    // printf("\n");
}

void swap(int64_t* a, int64_t* b) {
    *a ^= *b;
    *b ^= *a;
    *a ^= *b;
}

void op_stack_init() {
    __gc_stack_top = (size_t)(op_stack + MAX_OPNDS - 1);
    __gc_stack_bottom = (size_t)(op_stack + MAX_OPNDS);
}

int64_t* op_stack_get(size_t at) {
    //printf("stack get\n");
    if (OSBOT <= OSTOP + at + 1) {
        return 0;
    }
    return OSTOP + at + 1;
}

uint8_t op_stack_ensure_depth(size_t d) {
    if (OSTOP - d < OSBOT - MAX_OPNDS) {
        return 0;
    }
    return 1;
}

int64_t* unchecked_op_stack_get(size_t at) {
    return OSTOP + at + 1;
}

size_t op_stack_push(int64_t value) {
    if (OSTOP + 1 == op_stack) {
        return 1;
    }
    *OSTOP = value;
    __gc_stack_top -= sizeof(int64_t);
    return 0;
}

void unchecked_op_stack_push(int64_t value) {
    *OSTOP = value;
    __gc_stack_top -= sizeof(int64_t);
}

int64_t* op_stack_pop() {
    if (OSTOP + 1 == OSBOT) {
        return 0;
    }
    __gc_stack_top += sizeof(int64_t);
    return OSTOP;
}

int64_t* unchecked_op_stack_pop() {
    __gc_stack_top += sizeof(int64_t);
    return OSTOP;
}

int64_t* op_stack_pop_n(size_t n) {
    if (OSTOP + n > OSBOT) {
        return 0;
    }
    int64_t* l = OSTOP + 1, *r = OSTOP + n;
    while (l < r) {
        swap(l++, r--);
    }
    __gc_stack_top += sizeof(int64_t) * n;
    return OSTOP - n + 1;
}

int64_t* unchecked_op_stack_pop_n(size_t n) {
    int64_t* l = OSTOP + 1, *r = OSTOP + n;
    while (l < r) {
        swap(l++, r--);
    }
    __gc_stack_top += sizeof(int64_t) * n;
    return OSTOP - n + 1;
}

size_t op_stack_len() {
    return (size_t)(OSBOT - OSTOP - 1);
}
