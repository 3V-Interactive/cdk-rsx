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

#if defined(BARE_ARRAY)
typedef void *Heap[3][COLUMNS];
#define SLOT(heap, row) ((heap)[row][0])
#define ROW_BYTES(heap) sizeof((heap)[0])
#define BASE_OFFSET 0
#define ROW_INDEX(row) ((row) + 1)
#define INPUT_ROW 1
#elif defined(RECORD_ARRAY)
struct Record { void *values[COLUMNS]; };
typedef struct { unsigned char prefix[128]; struct Record partial[3]; } Heap;
#define SLOT(heap, row) ((heap).partial[row].values[0])
#define ROW_BYTES(heap) sizeof((heap).partial[0])
#define BASE_OFFSET offsetof(Heap, partial)
#define ROW_INDEX(row) (row)
#define INPUT_ROW 2
#else
typedef struct { unsigned char prefix[128]; void *partial[3][COLUMNS]; } Heap;
#define SLOT(heap, row) ((heap).partial[row][0])
#define ROW_BYTES(heap) sizeof((heap).partial[0])
#define BASE_OFFSET offsetof(Heap, partial)
#define ROW_INDEX(row) (row)
#define INPUT_ROW 2
#endif

static void apply(ROW_TYPE row, _Bool expected_new) {
  __CPROVER_assume(row == INPUT_ROW);
  Heap heap = {0};
  int old_value = 1, new_value = 2;
  SLOT(heap, 2) = &old_value;
#ifdef BYTE_ADDRESS
  void **head = (void **)((unsigned char *)&heap +
      BASE_OFFSET + (size_t)ROW_INDEX(row) * ROW_BYTES(heap));
#else
  void **head = &SLOT(heap, ROW_INDEX(row));
#endif
  *head = &new_value;
  if (expected_new)
    __CPROVER_assert(SLOT(heap, 2) == &new_value, "NARROW_ROW_WRITE");
  else
    __CPROVER_assert(SLOT(heap, 2) == &old_value, "NARROW_ROW_RETAINED_OLD");
}

void correct(ROW_TYPE row) { apply(row, 1); }
void incorrect(ROW_TYPE row) { apply(row, 0); }

#ifdef NATIVE
int main(void) {
#ifdef FALSE_POST
  incorrect(INPUT_ROW);
#else
  correct(INPUT_ROW);
#endif
  return 0;
}
#endif
