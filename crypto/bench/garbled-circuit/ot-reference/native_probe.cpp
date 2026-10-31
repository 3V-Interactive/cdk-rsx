// Qualification fixture only. This calls the pinned backend's public methods;
// it contains no OT implementation and is not part of the Rust algorithm crate.
#include <array>
#include <cstdint>
#include <cstring>
#include <exception>
#include <iostream>
#include <limits>
#include <stdexcept>
#include <tuple>
#include <type_traits>

#include "blake3.h"
#include "libOTe/Base/SimplestOT.h"
#include "libOTe/TwoChooseOne/SoftSpokenOT/SoftSpokenMalOtExt.h"
#include "cryptoTools/Common/Aligned.h"
#include "cryptoTools/Common/BitVector.h"
#include "cryptoTools/Common/CLP.h"
#include "cryptoTools/Crypto/RandomOracle.h"
#include "coproto/Socket/LocalAsyncSock.h"
#include "macoro/sync_wait.h"
#include "macoro/when_all.h"

#ifdef GC_OT_UPSTREAM_AUDITS
#include "libOTe_Tests/BaseOT_Tests.h"
#include "libOTe_Tests/SoftSpoken_Tests.h"
#endif

namespace {
using namespace osuCrypto;

// General fixture randomness uses the requested context/material. Only the
// backend's documented seed constructor receives the resulting first 16 bytes.
void privateBytes(std::uint64_t query, std::uint8_t purpose,
                  void* output, std::size_t outputSize) {
    std::array<std::uint8_t, 73> material{};
    for (std::size_t i = 0; i < 32; ++i) {
        material[i] = static_cast<std::uint8_t>(i + 1);
        material[32 + i] = static_cast<std::uint8_t>(0xa0 + i);
    }
    for (std::size_t i = 0; i < 8; ++i)
        material[64 + i] = static_cast<std::uint8_t>(query >> (8 * i));
    material[72] = purpose;
    blake3_hasher h;
    blake3_hasher_init_derive_key(&h, "p2p-gc-bench/v1/private-rng");
    blake3_hasher_update(&h, material.data(), material.size());
    blake3_hasher_finalize(&h, static_cast<std::uint8_t*>(output), outputSize);
    // This fixture's seeds are deliberately public; production randomness is
    // supplied by the caller. Erase the explicit derivation buffers anyway.
    volatile std::uint8_t* erase = material.data();
    for (std::size_t i = 0; i < material.size(); ++i) erase[i] = 0;
}

PRNG fixturePrng(std::uint64_t query, std::uint8_t purpose) {
    block backendSeed;
    privateBytes(query, purpose, &backendSeed, sizeof(backendSeed));
    auto rng = PRNG(backendSeed);
    volatile std::uint8_t* erase = reinterpret_cast<std::uint8_t*>(&backendSeed);
    for (std::size_t i = 0; i < sizeof(backendSeed); ++i) erase[i] = 0;
    return rng;
}

void complete(macoro::task<> first, macoro::task<> second) {
    auto results = macoro::sync_wait(
        macoro::when_all_ready(std::move(first), std::move(second)));
    std::exception_ptr error;
    try { std::get<0>(results).result(); }
    catch (...) { error = std::current_exception(); }
    try { std::get<1>(results).result(); }
    catch (...) { if (!error) error = std::current_exception(); }
    if (error) std::rethrow_exception(error);
}

void portabilityBound() {
    SubspaceVoleReceiver<RepetitionCode> receiver;
    receiver.init(2, 64);
    auto sockets = coproto::LocalAsyncSocket::makePair();
    bool rejected = false;
    try {
        (void)receiver.recv(sockets[0],
            std::numeric_limits<std::size_t>::max() / sizeof(block) + 1);
    } catch (const std::length_error&) { rejected = true; }
    if (!rejected) throw std::runtime_error("Oversized portable receive was accepted");
    std::cout << "{\"kind\":\"portability-test\",\"name\":\"checked-receive-size\",\"ok\":true}\n";
}

void badUniformCommitment() {
    auto rng = fixturePrng(0, 0x34);
    auto sockets = coproto::LocalAsyncSocket::makePair();
    SimplestOT receiver;
    BitVector choices(1);
    AlignedVector<block> output(1);
    auto badSender = [&]() -> macoro::task<> {
        // Canonical Edwards25519 generator followed by a deliberately false
        // zero commitment. This fixture tests the backend's decommitment check.
        std::vector<std::uint8_t> setup(32 + RandomOracle::HashSize, 0);
        setup[0] = 0x58;
        for (std::size_t i = 1; i < 32; ++i) setup[i] = 0x66;
        co_await sockets[0].send(std::move(setup));
        std::vector<std::uint8_t> response(32);
        co_await sockets[0].recv(response);
        block seed = ZeroBlock;
        co_await sockets[0].send(seed);
    };
    bool rejected = false;
    try { complete(badSender(), receiver.receive(choices, output, rng, sockets[1])); }
    catch (const std::runtime_error& error) {
        rejected = std::string(error.what()).find("bad seed decommitment") != std::string::npos;
    }
    if (!rejected) throw std::runtime_error("Uniform seed decommitment was not rejected");
    std::cout << "{\"kind\":\"base-ot-test\",\"name\":\"bad-uniform-seed-commitment\",\"ok\":true}\n";
}

void baseOnly() {
    auto senderRng = fixturePrng(0, 0x36);
    auto receiverRng = fixturePrng(0, 0x37);
    auto sockets = coproto::LocalAsyncSocket::makePair();
    SimplestOT sender, receiver;
    AlignedVector<std::array<block, 2>> messages(128);
    AlignedVector<block> output(128);
    BitVector choices(128);
    privateBytes(0, 0x38, choices.data(), choices.sizeBytes());
    complete(sender.send(messages, senderRng, sockets[0]),
             receiver.receive(choices, output, receiverRng, sockets[1]));
    for (std::size_t i = 0; i < 128; ++i)
        if (output[i] != messages[i][choices[i]])
            throw std::runtime_error("Base OT output mismatch");
    std::cout << "{\"kind\":\"base-ot-control\",\"base_ots\":128,"
              << "\"checked_outputs\":128,\"transport_bytes\":"
              << sockets[0].bytesSent() + sockets[1].bytesSent()
              << ",\"ok\":true}\n";
}

void chosen(std::uint64_t count) {
    auto senderRng = fixturePrng(count, 0x30);
    auto receiverRng = fixturePrng(count, 0x31);
    auto sockets = coproto::LocalAsyncSocket::makePair();
    SoftSpokenMalOtSender sender;
    SoftSpokenMalOtReceiver receiver;
    SimplestOT baseReceiver, baseSender;
    if (!baseReceiver.mUniformOTs || !baseSender.mUniformOTs ||
        sender.baseOtCount() != 128 || receiver.baseOtCount() != 128)
        throw std::runtime_error("Pinned backend defaults changed");

    AlignedVector<std::array<block, 2>> messages(count);
    AlignedVector<block> outputs(count);
    BitVector choices(count);
    privateBytes(count, 0x32, messages.data(), messages.size() * sizeof(messages[0]));
    privateBytes(count, 0x33, choices.data(), choices.sizeBytes());

    // The public extension sender is the base receiver. Both base methods
    // execute here. No chosen seed is substituted for base OT.
    complete(sender.genBaseOts(baseReceiver, senderRng, sockets[0]),
             receiver.genBaseOts(baseSender, receiverRng, sockets[1]));
    const auto baseSent = sockets[0].bytesSent() + sockets[1].bytesSent();
    complete(sender.sendChosen(messages, senderRng, sockets[0]),
             receiver.receiveChosen(choices, outputs, receiverRng, sockets[1]));

    for (std::uint64_t i = 0; i < count; ++i)
        if (outputs[i] != messages[i][choices[i]])
            throw std::runtime_error("Chosen-message OT output mismatch");
    const auto allSent = sockets[0].bytesSent() + sockets[1].bytesSent();
    if (sockets[0].bytesSent() != sockets[1].bytesReceived() ||
        sockets[1].bytesSent() != sockets[0].bytesReceived())
        throw std::runtime_error("Backend transport byte counters disagree");
    const auto chunks = (count + 64 + 127) / 128;
    std::cout << "{\"kind\":\"chosen-message\",\"logical_ots\":" << count
              << ",\"base_ots\":" << sender.baseOtCount()
              << ",\"internal_ots\":" << chunks * 128
              << ",\"base_transport_bytes\":" << baseSent
              << ",\"total_transport_bytes\":" << allSent
              << ",\"sender_transport_bytes\":" << sockets[0].bytesSent()
              << ",\"receiver_transport_bytes\":" << sockets[1].bytesSent()
              << ",\"chosen_mask_payload_bytes\":" << count * 32
              << ",\"checked_outputs\":" << count << ",\"ok\":true}\n";
    // Clear the explicit message/output buffers while they are still owned.
    for (auto& pair : messages) pair = {ZeroBlock, ZeroBlock};
    for (auto& output : outputs) output = ZeroBlock;
}
}

int main(int argc, char** argv) {
    try {
        if (argc == 2) {
            const std::string argument(argv[1]);
            if (argument == "noop") {
                std::cout << "{\"kind\":\"noop-control\",\"ok\":true}\n";
                return 0;
            }
            if (argument == "base128") { baseOnly(); return 0; }
            for (const auto count : {8u, 80u, 800u, 8000u}) {
                if (argument == std::to_string(count)) {
                    chosen(count);
                    return 0;
                }
            }
            throw std::invalid_argument("Allowed arguments: 8, 80, 800, 8000, base128, noop");
        }
        if (argc != 1) throw std::invalid_argument("Expected zero or one logical-count argument");
        portabilityBound();
        badUniformCommitment();
#ifdef GC_OT_UPSTREAM_AUDITS
        osuCrypto::CLP options;
        tests_libOTe::Bot_Simplest_Test();
        std::cout << "{\"kind\":\"upstream-test\",\"name\":\"Bot_Simplest_Test\",\"ok\":true}\n";
        tests_libOTe::Vole_SoftSpokenSmall_Audit_Test(options);
        std::cout << "{\"kind\":\"upstream-test\",\"name\":\"Vole_SoftSpokenSmall_Audit_Test\",\"ok\":true}\n";
        tests_libOTe::OtExt_SoftSpoken_AesState_Audit_Test(options);
        std::cout << "{\"kind\":\"upstream-test\",\"name\":\"OtExt_SoftSpoken_AesState_Audit_Test\",\"ok\":true}\n";
        tests_libOTe::OtExt_SoftSpoken_BufferState_Audit_Test(options);
        std::cout << "{\"kind\":\"upstream-test\",\"name\":\"OtExt_SoftSpoken_BufferState_Audit_Test\",\"ok\":true}\n";
#endif
        for (const auto count : {8u, 80u, 800u, 8000u}) chosen(count);
    } catch (const std::exception& error) {
        std::cerr << "OT qualification failed: " << error.what() << '\n';
        return 1;
    }
}
