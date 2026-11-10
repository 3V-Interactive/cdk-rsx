/* Standalone public-data metering control: no SDK, buffers, globals or allocator. */
__attribute__((import_module("ic0"), import_name("msg_reply")))
void reply(void);

__attribute__((export_name("canister_query q1")))
void q1(void) {
    *(volatile unsigned char *)65536UL = 1;
    reply();
}

__attribute__((export_name("canister_query q2")))
void q2(void) {
    *(volatile unsigned char *)65536UL = 1;
    *(volatile unsigned char *)131072UL = 1;
    reply();
}

__attribute__((export_name("canister_update u1")))
void u1(void) {
    *(volatile unsigned char *)65536UL = 1;
    reply();
}

__attribute__((export_name("canister_update u2")))
void u2(void) {
    *(volatile unsigned char *)65536UL = 1;
    *(volatile unsigned char *)131072UL = 1;
    reply();
}
