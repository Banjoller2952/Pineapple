# ============================================================================
# CMakeLists.txt: Proyek WiFi Pineapple Pure C (v15.4)
# ============================================================================

cmake_minimum_required(VERSION 3.10)
project(wifi_pineapple C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)

# Flag kompilasi ketat untuk menjamin kepatuhan standar C11 dan keamanan memori
set(CMAKE_C_FLAGS "${CMAKE_C_FLAGS} -Wall -Wextra -O2 -pthread")

# Pustaka pendukung: pthread (Multi-threading) dan dl (Dynamic Plugin Loader)
set(CMAKE_C_FLAGS "${CMAKE_C_FLAGS} -ldl")

set(TARGET wifi_pineapple)

# Seluruh berkas source code C dari Fase 1 hingga Fase 12
set(SRCS
    main.c
    core/rogue_ap.c
    core/sniffer.c
    core/channel_hopper.c
    attack/karma.c
    attack/deauth.c
    attack/beacon_flood.c
    attack/wps_attack.c
    server/dhcp.c
    server/dns.c
    server/evil_portal.c
    server/ssl_strip.c
    mitm/capture.c
    mitm/session_hijack.c
    mitm/browser_exploit.c
    mitm/advanced_mitm.c
    mitm/proxy.c
    capture/handshake.c
    capture/client_db.c
    modules/module.c
    modules/multi_target.c
    modules/auto_exploit.c
    filter/filter.c
    report/report.c
    utils/utils.c
    utils/logger.c
)

add_executable(${TARGET} ${SRCS})

target_include_directories(${TARGET} PRIVATE .)

# Link library
target_link_libraries(${TARGET} pthread dl)

# Pesan setelah build berhasil
add_custom_command(TARGET ${TARGET} POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E echo "Build Berhasil: ${TARGET} (v15.4 Ready for Action)"
    COMMENT "Build selesai"
)