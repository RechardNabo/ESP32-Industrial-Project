CXX = g++
CXXFLAGS = -std=c++14 -Wall -Wextra -Werror -O2 -DOTA_DISABLE_LOGS
FW = ../../esp32_ota_server
SHIM = ../host_compat
SRC = $(FW)/src/domain/ota_state.cpp

.PHONY: all test clean
all: test

test: build/test_ota_contract.exe
	./build/test_ota_contract.exe

build/test_ota_contract.exe: test_ota_contract.cpp $(SRC) $(FW)/src/domain/ota_state.h $(FW)/src/domain/heartbeat_domain.h $(FW)/ota_config.h
	@mkdir -p build
	$(CXX) $(CXXFLAGS) -I$(SHIM) -I$(FW) test_ota_contract.cpp $(SRC) -o $@

clean:
	rm -rf build
