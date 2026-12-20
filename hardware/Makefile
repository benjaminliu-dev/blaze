all: standard v5
standard:
	g++ -c mapv5.cc -o mapv5-local.o
	ar rcs libmapv5-local.a mapv5-local.o
	rm mapv5-local.o
v5:
	arm-none-eabi-g++ -c mapv5.cc -o mapv5-embedded.o
	arm-none-eabi-ar rcs libmapv5-embedded.a mapv5-embedded.o
	rm mapv5-embedded.o