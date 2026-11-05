// Defined C reproduction of the nested-array symbolic-write discrepancy.
// Every pointer is live and row 2, column 0 is within this complete object.
#include <stddef.h>
#ifdef NATIVE
#include <stdio.h>
#include <stdlib.h>
static void __CPROVER_assume(_Bool value) {
  if (!value) abort();
}
static void __CPROVER_assert(_Bool value, const char *message) {
  if (!value) {
    fprintf(stderr, "%s\n", message);
    exit(101);
  }
}
#else
void __CPROVER_assume(_Bool);
void __CPROVER_assert(_Bool, const char *);
#endif

#ifndef ROW_TYPE
#define ROW_TYPE unsigned char
#endif
#ifndef COLUMNS
#define COLUMNS 77
#endif

struct Heap {
  unsigned char prefix[128];
  void *partial[3][COLUMNS];
};

static void apply(ROW_TYPE row, _Bool expected_new) {
  __CPROVER_assume(row == 2);
  struct Heap heap = {0};
  int old_value = 1, new_value = 2;
  heap.partial[2][0] = &old_value;
#ifdef BYTE_ADDRESS
  void **head = (void **)((unsigned char *)&heap +
      offsetof(struct Heap, partial) + (size_t)row * sizeof(heap.partial[0]));
#else
  void **head = &heap.partial[row][0];
#endif
  *head = &new_value;
  if (expected_new)
    __CPROVER_assert(heap.partial[2][0] == &new_value, "NARROW_ROW_WRITE");
  else
    __CPROVER_assert(heap.partial[2][0] == &old_value, "NARROW_ROW_RETAINED_OLD");
}

void correct(ROW_TYPE row) { apply(row, 1); }
void incorrect(ROW_TYPE row) { apply(row, 0); }

#ifdef NATIVE
int main(void) {
#ifdef FALSE_POST
  incorrect(2);
#else
  correct(2);
#endif
  return 0;
}
#endif
