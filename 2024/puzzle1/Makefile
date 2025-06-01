TARGET = bin/answer
SRC = $(wildcard src/*.c)
OBJ = $(patsubst src/%.c, obj/%.0, $(src))

run: clean default

default: $(TARGET)

clean:
	rm -f obj/*.obj
	rm -f bin/*

$(TARGET): $(OBJ)
	gcc -o $@ $?

obj/%.o : src/%.c
	gcc $< -o $@ -Iinclude

