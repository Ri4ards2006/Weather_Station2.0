// Host-compilable extraction of the exact C++ logic from
// firmware/main/V1.3/V1.3_ImprovedVersion_GasSensor/V1.3_ImprovedVersion_GasSensor.ino
// Used to prove bit-exact parity against Rust `weather-station-core`.
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>

static float measureDistanceCM_from_us(unsigned int duration) {
    if (duration == 0) return -1.0f;
    return (duration * 0.0343f) / 2.0f;
}

static const char* triggerAlarm_ref(float distance, float temperature, int mqValue) {
    bool badAir   = (mqValue >= 700);
    bool warnAir  = (mqValue >= 400 && mqValue < 700);
    bool closeObj = (distance >= 0.0f && distance < 10.0f);
    bool warnDist = (distance >= 0.0f && distance < 20.0f);
    bool hotTemp  = (!std::isnan(temperature) && temperature > 40.0f);

    if (badAir || closeObj || hotTemp) return "critical";
    if (warnAir || warnDist)           return "warning";
    return "normal";
}

int main() {
    if (measureDistanceCM_from_us(0) != -1.0f ||
        std::fabs(measureDistanceCM_from_us(1000) - 17.15f) >= 1e-4f) {
        std::fprintf(stderr, "HC-SR04 reference math check failed\n");
        return 1;
    }

    struct Case { float temp; float press; float dist; int mq; };
    Case cases[] = {
        {22.50f, 1013.25f, 45.00f, 280},
        {26.80f, 1009.40f, 15.50f, 450},
        {42.10f, 998.00f,  8.20f,  760},
    };
    for (const auto& c : cases) {
        const char* alarm = triggerAlarm_ref(c.dist, c.temp, c.mq);
        std::printf("TEMP:%.2f\nPRESS:%.2f\nDIST:%.2f\nMQ135:%d\n",
                    c.temp, c.press, c.dist, c.mq);
        std::printf("weather/station-01/telemetry|{\"node\":\"station-01\",\"temp_c\":%.2f,\"pressure_hpa\":%.2f,\"distance_cm\":%.2f,\"mq135\":%d,\"alarm\":\"%s\"}\n",
                    c.temp, c.press, c.dist, c.mq, alarm);
    }
    return 0;
}
