#include <chrono>
#include <cstdint>
#include <iostream>
#include <vector>
#include <cstdlib>

static std::vector<std::uint64_t> input(std::size_t n, std::uint64_t seed, std::uint64_t mul, std::uint64_t add, std::uint64_t mod) {
    std::vector<std::uint64_t> v; v.reserve(n);
    for(std::size_t i=0;i<n;++i) v.push_back((static_cast<std::uint64_t>(i)*mul+add)%mod);
    return v;
}
static std::uint64_t kernel(const std::vector<std::uint64_t>& a,const std::vector<std::uint64_t>& b) {
    std::uint64_t acc=0; for(std::size_t i=0;i<a.size();++i) acc+=a[i]*b[i]; return acc;
}
int main(int argc,char** argv) {
    const std::size_t n=argc>1?std::strtoull(argv[1],nullptr,10):4096;
    const std::uint64_t iterations=argc>2?std::strtoull(argv[2],nullptr,10):1000;
    auto a=input(n,0,17,3,1009); auto b=input(n,0,29,7,1013);
    const auto expected=kernel(a,b); std::uint64_t checksum=0;
    const auto start=std::chrono::steady_clock::now();
    for(std::uint64_t i=0;i<iterations;++i) checksum+=kernel(a,b);
    const auto elapsed=std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now()-start).count();
    if(checksum!=expected*iterations){std::cerr<<"checksum mismatch\n";return 1;}
    std::cout<<"engine=cpp n="<<n<<" iterations="<<iterations<<" elapsed_ns="<<elapsed<<" ns_per_iteration="<<(iterations?double(elapsed)/iterations:0)<<" checksum="<<checksum<<"\n";
}
