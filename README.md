# Converter tools for STH/USDT

# Tests
```
cargo test --no-default-features
```

# Usage
```
let service = AddressService::<STH, USDT>::new(from, to);

let from = service.from();
let to = service.to();

println!("{}", from.get());
println!("{}", to.get());
```
