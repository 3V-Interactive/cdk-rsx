/* Same public arithmetic with bounded inner-loop unrolling. */
#define br_i31_montymul rsx_rsa_public31_compact_montymul
#define br_i31_to_monty rsx_rsa_public31_to_monty
#define RSX_RSA_NAME(n) rsx_rsa_public31_compact_##n
#define RSX_RSA_NORMAL_BASE 1
#include "adapter.h"
