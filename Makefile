SCAD_DIR := build/scad
STL_DIR := build/stl
DESIGNS := $(basename $(notdir $(wildcard src/bin/*.rs)))

.PHONY: all scad stl clean list

all: stl

list:
	@printf "%s\n" $(DESIGNS)

scad: $(DESIGNS:%=$(SCAD_DIR)/%.scad)

stl: $(DESIGNS:%=$(STL_DIR)/%.stl)

$(SCAD_DIR) $(STL_DIR):
	mkdir -p $@

$(SCAD_DIR)/%.scad: src/bin/%.rs | $(SCAD_DIR)
	cargo run --quiet --release --bin $* > $@

$(STL_DIR)/%.stl: $(SCAD_DIR)/%.scad | $(STL_DIR)
	openscad-nightly -m make -o $@ $<

clean:
	rm -rf build
