#include <chrono>
#include <cstdint>
#include <iostream>
#include <vector>
#include <string>
static std::vector<std::uint32_t> make_input(std::size_t n) { std::vector<std::uint32_t> v; v.reserve(n); std::uint32_t x=0x12345678u; for(std::size_t i=0;i<n;++i){x^=x<<13;x^=x>>17;x^=x<<5;v.push_back(x%1000u);}return v;}
static std::uint64_t kernel(const std::vector<std::uint32_t>& v){std::uint64_t sum=0;for(auto x:v)sum+=static_cast<std::uint64_t>(x)*x+x;return sum;}
int main(int argc,char** argv){const std::size_t n=argc>1?static_cast<std::size_t>(std::stoull(argv[1])):1000000;const unsigned reps=5;const auto data=make_input(n);std::uint64_t checksum=0;const auto start=std::chrono::steady_clock::now();for(unsigned i=0;i<reps;++i)checksum^=kernel(data);const auto stop=std::chrono::steady_clock::now();const auto ns=std::chrono::duration_cast<std::chrono::nanoseconds>(stop-start).count();std::cout<<"language=c++ n="<<n<<" repetitions="<<reps<<" elapsed_ns="<<ns<<" checksum="<<checksum<<"\n";}
