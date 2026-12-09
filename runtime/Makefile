CC ?= cc
AR ?= ar
NM ?= nm
CFLAGS ?= -O2
RUNTIME_CFLAGS := $(CFLAGS) -std=c11 -Wall -Wextra -Werror -Iinclude

BUILD_DIR ?= ../build/runtime
BUILD_CONFIGURATION := $(BUILD_DIR)/build-config.txt
RUNTIME_OBJECT := $(BUILD_DIR)/skald_runtime.o
PANIC_OBJECT := $(BUILD_DIR)/panic.o
IO_OBJECT := $(BUILD_DIR)/io.o
MATH_OBJECT := $(BUILD_DIR)/math.o
# Keep primitive adapters as libm calls, even with host ISA flags.
MATH_LIBM_FUNCTIONS := erf erfc sinh cosh tanh asinh acosh atanh asin acos atan atan2 sin cos tan cbrt hypot pow fma fmod remainder scalbn exp exp2 expm1 log log2 log10 log1p
MATH_CFLAGS := $(RUNTIME_CFLAGS) -ffp-contract=off $(addprefix -fno-builtin-,$(MATH_LIBM_FUNCTIONS))
MATH_LDLIBS := -lm
UNSAFE_MATH_FLAGS := $(filter -ffast-math -Ofast -ffinite-math-only -fno-signed-zeros -fassociative-math -freciprocal-math -funsafe-math-optimizations,$(CFLAGS))
OBJECTS := $(RUNTIME_OBJECT) $(PANIC_OBJECT) $(IO_OBJECT) $(MATH_OBJECT)
ARCHIVE := $(BUILD_DIR)/libskald_runtime.a

TEST_DIR := ../tests/runtime
TEST_SUPPORT_SOURCE := $(TEST_DIR)/runtime_test_support.c
TEST_SUPPORT_HEADER := $(TEST_DIR)/runtime_test_support.h
TEST_SUPPORT_OBJECT := $(BUILD_DIR)/runtime_test_support.o
CONTRACT_TEST_SOURCE := $(TEST_DIR)/test_runtime_contract.c
CONTRACT_TEST_BINARY := $(BUILD_DIR)/test_runtime_contract
SYMBOL_TEST_SCRIPT := $(TEST_DIR)/check_runtime_symbols.sh
BUILD_CONFIGURATION_TEST_SCRIPT := $(TEST_DIR)/check_runtime_build_configuration.sh
PANIC_TEST_SOURCE := $(TEST_DIR)/test_runtime_panic.c
PANIC_TEST_BINARY := $(BUILD_DIR)/test_runtime_panic
PANIC_NO_ALLOCATION_TEST_SOURCE := $(TEST_DIR)/test_runtime_panic_no_allocation.c
PANIC_NO_ALLOCATION_TEST_BINARY := $(BUILD_DIR)/test_runtime_panic_no_allocation
ALLOCATION_TEST_SOURCE := $(TEST_DIR)/test_runtime_allocation.c
ALLOCATION_TEST_BINARY := $(BUILD_DIR)/test_runtime_allocation
ALLOCATION_FAILURE_TEST_SOURCE := $(TEST_DIR)/test_runtime_allocation_failure.c
ALLOCATION_FAILURE_TEST_BINARY := $(BUILD_DIR)/test_runtime_allocation_failure
IO_TEST_SOURCE := $(TEST_DIR)/test_runtime_io.c
IO_TEST_BINARY := $(BUILD_DIR)/test_runtime_io
IO_DEFECTS_TEST_SOURCE := $(TEST_DIR)/test_runtime_io_defects.c
IO_DEFECTS_TEST_BINARY := $(BUILD_DIR)/test_runtime_io_defects
MATH_TEST_SOURCE := $(TEST_DIR)/test_runtime_math.c
MATH_TEST_BINARY := $(BUILD_DIR)/test_runtime_math
TEST_BINARIES := $(CONTRACT_TEST_BINARY) $(ALLOCATION_TEST_BINARY) \
	$(ALLOCATION_FAILURE_TEST_BINARY) $(IO_TEST_BINARY) $(IO_DEFECTS_TEST_BINARY) \
	$(PANIC_TEST_BINARY) $(PANIC_NO_ALLOCATION_TEST_BINARY) $(MATH_TEST_BINARY)

.PHONY: all test clean FORCE

all: $(ARCHIVE)

$(BUILD_DIR):
	mkdir -p $(BUILD_DIR)

FORCE:

$(BUILD_CONFIGURATION): FORCE | $(BUILD_DIR)
	$(if $(UNSAFE_MATH_FLAGS),$(error Skald math requires strict floating-point compilation: $(UNSAFE_MATH_FLAGS)))
	@temporary="$@.$$$$.tmp"; \
	trap 'rm -f "$$temporary"' 0 1 2 3 15; \
	{ \
		printf 'format=%s\n' '1'; \
		printf 'cc=%s\n' "$(CC)"; \
		printf 'ar=%s\n' "$(AR)"; \
		printf 'cflags=%s\n' "$(RUNTIME_CFLAGS)"; \
		printf 'math_cflags=%s\n' "$(MATH_CFLAGS)"; \
		printf 'math_ldlibs=%s\n' "$(MATH_LDLIBS)"; \
	} > "$$temporary"; \
	if test -r "$@" && cmp -s "$@" "$$temporary"; then \
		:; \
	else \
		rm -f $(OBJECTS) $(ARCHIVE) $(TEST_SUPPORT_OBJECT) $(TEST_BINARIES); \
		mv -f "$$temporary" "$@"; \
	fi

$(RUNTIME_OBJECT): src/skald_runtime.c include/skald_runtime.h $(BUILD_CONFIGURATION) | $(BUILD_DIR)
	$(CC) $(RUNTIME_CFLAGS) -c src/skald_runtime.c -o $(RUNTIME_OBJECT)

$(PANIC_OBJECT): src/panic.c include/skald_runtime.h $(BUILD_CONFIGURATION) | $(BUILD_DIR)
	$(CC) $(RUNTIME_CFLAGS) -c src/panic.c -o $(PANIC_OBJECT)

$(IO_OBJECT): src/io.c include/skald_runtime.h $(BUILD_CONFIGURATION) | $(BUILD_DIR)
	$(CC) $(RUNTIME_CFLAGS) -c src/io.c -o $(IO_OBJECT)

$(MATH_OBJECT): src/math.c include/skald_math.h include/skald_runtime.h $(BUILD_CONFIGURATION) | $(BUILD_DIR)
	$(CC) $(MATH_CFLAGS) -c src/math.c -o $(MATH_OBJECT)

$(ARCHIVE): $(OBJECTS)
	$(AR) rcs $(ARCHIVE) $(OBJECTS)

$(TEST_SUPPORT_OBJECT): $(TEST_SUPPORT_SOURCE) $(TEST_SUPPORT_HEADER) $(BUILD_CONFIGURATION) | $(BUILD_DIR)
	$(CC) $(RUNTIME_CFLAGS) -c $(TEST_SUPPORT_SOURCE) -o $(TEST_SUPPORT_OBJECT)

$(CONTRACT_TEST_BINARY): $(CONTRACT_TEST_SOURCE) $(ARCHIVE) include/skald_runtime.h
	$(CC) $(RUNTIME_CFLAGS) $(CONTRACT_TEST_SOURCE) $(ARCHIVE) -o $(CONTRACT_TEST_BINARY)

$(ALLOCATION_TEST_BINARY): $(ALLOCATION_TEST_SOURCE) $(ARCHIVE) include/skald_runtime.h
	$(CC) $(RUNTIME_CFLAGS) $(ALLOCATION_TEST_SOURCE) $(ARCHIVE) -o $(ALLOCATION_TEST_BINARY)

$(ALLOCATION_FAILURE_TEST_BINARY): $(ALLOCATION_FAILURE_TEST_SOURCE) $(TEST_SUPPORT_OBJECT) $(ARCHIVE) include/skald_runtime.h
	$(CC) $(RUNTIME_CFLAGS) $(ALLOCATION_FAILURE_TEST_SOURCE) $(TEST_SUPPORT_OBJECT) $(ARCHIVE) -o $(ALLOCATION_FAILURE_TEST_BINARY)

$(IO_TEST_BINARY): $(IO_TEST_SOURCE) $(TEST_SUPPORT_OBJECT) $(ARCHIVE) include/skald_runtime.h
	$(CC) $(RUNTIME_CFLAGS) $(IO_TEST_SOURCE) $(TEST_SUPPORT_OBJECT) $(ARCHIVE) -o $(IO_TEST_BINARY)

$(IO_DEFECTS_TEST_BINARY): $(IO_DEFECTS_TEST_SOURCE) $(TEST_SUPPORT_OBJECT) $(ARCHIVE) include/skald_runtime.h
	$(CC) $(RUNTIME_CFLAGS) $(IO_DEFECTS_TEST_SOURCE) $(TEST_SUPPORT_OBJECT) $(ARCHIVE) -o $(IO_DEFECTS_TEST_BINARY)

$(PANIC_TEST_BINARY): $(PANIC_TEST_SOURCE) $(TEST_SUPPORT_OBJECT) $(ARCHIVE) include/skald_runtime.h
	$(CC) $(RUNTIME_CFLAGS) $(PANIC_TEST_SOURCE) $(TEST_SUPPORT_OBJECT) $(ARCHIVE) -Wl,--wrap=write -o $(PANIC_TEST_BINARY)

$(PANIC_NO_ALLOCATION_TEST_BINARY): $(PANIC_NO_ALLOCATION_TEST_SOURCE) $(ARCHIVE) include/skald_runtime.h
	$(CC) $(RUNTIME_CFLAGS) $(PANIC_NO_ALLOCATION_TEST_SOURCE) $(ARCHIVE) \
		-Wl,--wrap=malloc,--wrap=calloc,--wrap=realloc,--wrap=free \
		-o $(PANIC_NO_ALLOCATION_TEST_BINARY)

$(MATH_TEST_BINARY): $(MATH_TEST_SOURCE) \
	$(TEST_DIR)/math_reference_cases.h \
	$(TEST_DIR)/remainder_reference_cases.h \
	$(TEST_DIR)/scaling_reference_cases.h \
	$(TEST_DIR)/exp_log_reference_cases.h \
	$(TEST_DIR)/roots_power_reference_cases.h \
	$(TEST_DIR)/trigonometry_reference_cases.h \
	$(TEST_DIR)/inverse_angles_reference_cases.h \
	$(TEST_DIR)/hyperbolic_reference_cases.h \
	$(TEST_DIR)/error_functions_reference_cases.h \
	$(ARCHIVE) \
	include/skald_math.h
	$(CC) $(MATH_CFLAGS) $(MATH_TEST_SOURCE) $(ARCHIVE) $(MATH_LDLIBS) -o $(MATH_TEST_BINARY)

test: $(TEST_BINARIES)
	sh $(BUILD_CONFIGURATION_TEST_SCRIPT)
	sh $(SYMBOL_TEST_SCRIPT) "$(NM)" "$(ARCHIVE)"
	$(CONTRACT_TEST_BINARY)
	$(ALLOCATION_TEST_BINARY)
	$(ALLOCATION_FAILURE_TEST_BINARY)
	$(IO_TEST_BINARY)
	$(IO_DEFECTS_TEST_BINARY)
	$(PANIC_TEST_BINARY)
	$(PANIC_NO_ALLOCATION_TEST_BINARY)
	$(MATH_TEST_BINARY)

clean:
	rm -f $(BUILD_CONFIGURATION) $(OBJECTS) $(ARCHIVE) $(TEST_SUPPORT_OBJECT) $(TEST_BINARIES)
