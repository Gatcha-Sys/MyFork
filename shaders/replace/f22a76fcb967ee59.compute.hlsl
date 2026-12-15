// Auto-lifted & GCN-optimized HLSL replacement (zero visual cuts).
// Matches victory-shader HostShader ABI: b0 space0, s0..sN space0, t*/u* space1, SM 6.6 ResourceDescriptorHeap.

cbuffer UserData : register(b0, space0) { uint4 ud[4]; };
ByteAddressBuffer g_srv_t254 : register(t254, space1);
RWByteAddressBuffer g_uav_u253 : register(u253, space1);

struct CB4096 { uint4 d[4096]; };
ConstantBuffer<CB4096> heap_cb(uint i) { ConstantBuffer<CB4096> r = ResourceDescriptorHeap[i]; return r; }
ByteAddressBuffer heap_bab(uint i) { ByteAddressBuffer r = ResourceDescriptorHeap[i]; return r; }
RWByteAddressBuffer heap_rwbab(uint i) { RWByteAddressBuffer r = ResourceDescriptorHeap[i]; return r; }
Buffer<float4> heap_buf(uint i) { Buffer<float4> r = ResourceDescriptorHeap[i]; return r; }
RWBuffer<float4> heap_rwbuf(uint i) { RWBuffer<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture1D<float4> heap_t1d(uint i) { Texture1D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2D<float4> heap_t2d(uint i) { Texture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture3D<float4> heap_t3d(uint i) { Texture3D<float4> r = ResourceDescriptorHeap[i]; return r; }
TextureCube<float4> heap_tcube(uint i) { TextureCube<float4> r = ResourceDescriptorHeap[i]; return r; }
Texture2DArray<float4> heap_t2da(uint i) { Texture2DArray<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<float4> heap_rw2d(uint i) { RWTexture2D<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<uint> heap_rw2du(uint i) { RWTexture2D<uint> r = ResourceDescriptorHeap[i]; return r; }
RWTexture3D<float4> heap_rw3d(uint i) { RWTexture3D<float4> r = ResourceDescriptorHeap[i]; return r; }

groupshared uint lds[512];

[numthreads(32, 1, 1)]
void main(uint3 gid : SV_GroupID, uint3 gtid : SV_GroupThreadID, uint gidx : SV_GroupIndex)
{
    uint v7 = 0u;
    uint v14 = 0u;
    uint v29 = 0u;
    uint v42 = 0u;
    uint v47 = 0u;
    uint v51 = 0u;
    uint v55 = 0u;
    uint v56 = 0u;
    uint v58 = 0u;
    uint v59 = 0u;
    uint v65 = 0u;
    uint v72 = 0u;
    uint v74 = 0u;
    uint v79 = 0u;
    float v80 = 0.0f;
    uint v81 = 0u;
    uint v83 = 0u;
    uint v86 = 0u;
    uint v94 = 0u;
    uint v100 = 0u;
    float v110 = 0.0f;
    float v112 = 0.0f;
    float v114 = 0.0f;
    float v116 = 0.0f;
    float v117 = 0.0f;
    float v123 = 0.0f;
    float v125 = 0.0f;
    float v127 = 0.0f;
    float v129 = 0.0f;
    float v131 = 0.0f;
    float v133 = 0.0f;
    float v134 = 0.0f;
    float v146 = 0.0f;
    float v150 = 0.0f;
    uint v160 = 0u;
    uint v217 = 0u;
    uint v220 = 0u;
    bool v225 = false;
    float v233 = 0.0f;
    uint v238 = 0u;
    float v245 = 0.0f;
    uint v249 = 0u;
    float v253 = 0.0f;
    uint v254 = 0u;
    bool v255 = false;
    uint v261 = 0u;
    uint v269 = 0u;
    float v278 = 0.0f;
    float v279 = 0.0f;
    float v280 = 0.0f;
    float v281 = 0.0f;
    uint v292 = 0u;
    uint v295 = 0u;
    float v303 = 0.0f;
    uint v312 = 0u;
    float v333 = 0.0f;
    uint v339 = 0u;
    uint v344 = 0u;
    uint v349 = 0u;
    uint v351 = 0u;
    uint v352 = 0u;
    uint v353 = 0u;
    uint v357 = 0u;
    uint v363 = 0u;
    uint v364 = 0u;
    float v366 = 0.0f;
    uint v367 = 0u;
    float v369 = 0.0f;
    uint v370 = 0u;
    float v372 = 0.0f;
    uint v373 = 0u;
    float v375 = 0.0f;
    float v377 = 0.0f;
    float v379 = 0.0f;
    float v381 = 0.0f;
    float v383 = 0.0f;
    uint v385 = 0u;
    uint v387 = 0u;
    uint v389 = 0u;
    uint v391 = 0u;
    uint v392 = 0u;
    uint v393 = 0u;
    uint v394 = 0u;
    uint v395 = 0u;
    float v396 = 0.0f;
    float v399 = 0.0f;
    float v402 = 0.0f;
    uint v412 = 0u;
    uint v414 = 0u;
    uint v417 = 0u;
    float v420 = 0.0f;
    uint v421 = 0u;
    float v422 = 0.0f;
    uint v423 = 0u;
    float v424 = 0.0f;
    bool v425 = false;
    bool v426 = false;
    bool v427 = false;
    uint v434 = 0u;
    uint v438 = 0u;
    uint v441 = 0u;
    bool v445 = false;
    bool v446 = false;
    bool v447 = false;
    bool v448 = false;
    uint v460 = 0u;
    float v470 = 0.0f;
    float v472 = 0.0f;
    uint v475 = 0u;
    uint v487 = 0u;
    uint v490 = 0u;
    uint v491 = 0u;
    uint v498 = 0u;
    uint v502 = 0u;
    uint v506 = 0u;
    uint v507 = 0u;
    uint v516 = 0u;
    uint v520 = 0u;
    float v522 = 0.0f;
    uint v544 = 0u;
    bool v547 = false;
    uint v566 = 0u;
    bool v569 = false;
    uint v588 = 0u;
    bool v591 = false;
    uint v593 = 0u;
    uint v594 = 0u;
    uint v596 = 0u;
    bool v598 = false;
    uint v634 = 0u;
    uint v656 = 0u;
    uint v678 = 0u;
    uint v697 = 0u;
    uint v698 = 0u;
    uint v704 = 0u;
    uint v711 = 0u;
    uint v719 = 0u;
    uint v723 = 0u;
    uint v726 = 0u;
    float v735 = 0.0f;
    uint v736 = 0u;
    float v737 = 0.0f;
    uint v738 = 0u;
    float v739 = 0.0f;
    uint v740 = 0u;
    uint v742 = 0u;
    uint v748 = 0u;
    uint v752 = 0u;
    uint v753 = 0u;
    uint v754 = 0u;
    uint v755 = 0u;
    uint v756 = 0u;
    uint v757 = 0u;
    uint v758 = 0u;
    uint v759 = 0u;
    uint v760 = 0u;
    uint v761 = 0u;
    uint v762 = 0u;
    uint v763 = 0u;
    uint v764 = 0u;
    uint v765 = 0u;
    uint v766 = 0u;
    uint v767 = 0u;
    uint v768 = 0u;
    uint v769 = 0u;
    uint v770 = 0u;
    uint v771 = 0u;
    uint v772 = 0u;
    uint v773 = 0u;
    uint v774 = 0u;
    uint v775 = 0u;
    uint v776 = 0u;
    uint v777 = 0u;
    uint v778 = 0u;
    uint v779 = 0u;
    uint v780 = 0u;
    uint v781 = 0u;
    uint v782 = 0u;
    uint v783 = 0u;
    uint v784 = 0u;
    uint v791 = 0u;
    uint v793 = 0u;
    uint v803 = 0u;
    uint v811 = 0u;
    uint v814 = 0u;
    uint v816 = 0u;
    uint v824 = 0u;
    uint v826 = 0u;
    uint v827 = 0u;
    uint v831 = 0u;
    uint v832 = 0u;
    uint v835 = 0u;
    uint v837 = 0u;
    uint v843 = 0u;
    uint v844 = 0u;
    uint v852 = 0u;
    uint v859 = 0u;
    uint v862 = 0u;
    uint v868 = 0u;
    uint v869 = 0u;
    uint v877 = 0u;
    uint v887 = 0u;
    uint v889 = 0u;
    uint v890 = 0u;
    uint v894 = 0u;
    uint v902 = 0u;
    uint v908 = 0u;
    uint v909 = 0u;
    uint v917 = 0u;
    uint v924 = 0u;
    uint v933 = 0u;
    uint v936 = 0u;
    uint v943 = 0u;
    uint v951 = 0u;
    uint v955 = 0u;
    uint v958 = 0u;
    uint v961 = 0u;
    uint v968 = 0u;
    uint v976 = 0u;
    uint v980 = 0u;
    uint v983 = 0u;
    uint v990 = 0u;
    uint v999 = 0u;
    uint v1005 = 0u;
    uint v1006 = 0u;
    uint v1014 = 0u;
    uint v1021 = 0u;
    uint v1024 = 0u;
    uint v1026 = 0u;
    uint v1027 = 0u;
    uint v1028 = 0u;
    uint v1031 = 0u;
    uint v1032 = 0u;
    uint v1033 = 0u;
    uint v1034 = 0u;
    uint v1035 = 0u;
    uint v1036 = 0u;
    uint v1037 = 0u;
    uint v1043 = 0u;
    uint v1045 = 0u;
    uint v1046 = 0u;
    uint v1047 = 0u;
    uint v1048 = 0u;
    uint v1049 = 0u;
    uint v1050 = 0u;
    uint v1051 = 0u;
    uint v1052 = 0u;
    uint v1053 = 0u;
    float v1057 = 0.0f;
    float v1058 = 0.0f;
    uint64_t v1060 = 0ull;
    float v1065 = 0.0f;
    float v1066 = 0.0f;
    uint v1067 = 0u;
    float v1068 = 0.0f;
    float v1069 = 0.0f;
    uint v1070 = 0u;
    float v1074 = 0.0f;
    float v1075 = 0.0f;
    float v1076 = 0.0f;
    float v1077 = 0.0f;
    uint v1089 = 0u;
    uint v1091 = 0u;
    uint v1096 = 0u;
    uint v1102 = 0u;
    uint v1103 = 0u;
    bool v1110 = false;
    uint v1112 = 0u;
    uint v1116 = 0u;
    uint v1117 = 0u;
    bool v1120 = false;
    uint v1275 = 0u;
    uint v1277 = 0u;
    uint v1279 = 0u;
    uint v1281 = 0u;
    uint v1285 = 0u;
    uint v1287 = 0u;
    uint v1289 = 0u;
    uint v1291 = 0u;
    float v1324 = 0.0f;
    float v1326 = 0.0f;
    float v1327 = 0.0f;
    float v1329 = 0.0f;
    float v1330 = 0.0f;
    float v1332 = 0.0f;
    float v1333 = 0.0f;
    float v1335 = 0.0f;
    float v1336 = 0.0f;
    float v1338 = 0.0f;
    float v1339 = 0.0f;
    float v1341 = 0.0f;
    float v1342 = 0.0f;
    float v1344 = 0.0f;
    float v1345 = 0.0f;
    float v1347 = 0.0f;
    float v1348 = 0.0f;
    float v1350 = 0.0f;
    float v1351 = 0.0f;
    float v1353 = 0.0f;
    float v1354 = 0.0f;
    float v1356 = 0.0f;
    float v1357 = 0.0f;
    float v1359 = 0.0f;
    float v1363 = 0.0f;
    float v1364 = 0.0f;
    float v1365 = 0.0f;
    float v1366 = 0.0f;
    float v1369 = 0.0f;
    float v1370 = 0.0f;
    float v1371 = 0.0f;
    float v1372 = 0.0f;
    float v1375 = 0.0f;
    float v1376 = 0.0f;
    float v1377 = 0.0f;
    float v1378 = 0.0f;
    uint v1379 = 0u;
    uint v1387 = 0u;
    uint v1393 = 0u;
    uint v1394 = 0u;
    bool v1401 = false;
    uint v1403 = 0u;
    float v1409 = 0.0f;
    float v1410 = 0.0f;
    float v1411 = 0.0f;
    float v1412 = 0.0f;
    float v1415 = 0.0f;
    float v1416 = 0.0f;
    float v1417 = 0.0f;
    float v1418 = 0.0f;
    float v1421 = 0.0f;
    float v1422 = 0.0f;
    float v1423 = 0.0f;
    float v1424 = 0.0f;
    bool v1426 = false;
    float v1427 = 0.0f;
    float v1428 = 0.0f;
    float v1429 = 0.0f;
    float v1430 = 0.0f;
    float v1431 = 0.0f;
    float v1432 = 0.0f;
    float v1433 = 0.0f;
    float v1434 = 0.0f;
    float v1435 = 0.0f;
    float v1436 = 0.0f;
    float v1437 = 0.0f;
    float v1438 = 0.0f;
    float v1439 = 0.0f;
    float v1440 = 0.0f;
    float v1441 = 0.0f;
    float v1442 = 0.0f;
    float v1443 = 0.0f;
    float v1444 = 0.0f;
    float v1445 = 0.0f;
    float v1446 = 0.0f;
    float v1447 = 0.0f;
    float v1448 = 0.0f;
    float v1449 = 0.0f;
    float v1450 = 0.0f;
    uint v1614 = 0u;
    uint v1619 = 0u;
    uint v1621 = 0u;
    uint v1622 = 0u;
    uint v1624 = 0u;
    uint v1625 = 0u;
    uint v1626 = 0u;
    uint v1627 = 0u;
    uint v1628 = 0u;
    bool v1647 = false;
    uint v1648 = 0u;
    uint v1649 = 0u;
    uint v1650 = 0u;
    uint v1655 = 0u;
    uint v1661 = 0u;
    uint v1662 = 0u;
    uint v1670 = 0u;
    uint v1677 = 0u;
    uint v1679 = 0u;
    uint v1681 = 0u;
    uint v1683 = 0u;
    uint v1684 = 0u;
    uint v1685 = 0u;
    uint v1686 = 0u;
    uint v1687 = 0u;
    uint v1688 = 0u;
    uint v1689 = 0u;
    uint v1691 = 0u;
    uint v1692 = 0u;
    uint v1693 = 0u;
    uint v1694 = 0u;
    uint v1695 = 0u;
    uint v1696 = 0u;
    uint v1697 = 0u;
    uint v1698 = 0u;
    uint v1699 = 0u;
    uint v1700 = 0u;
    uint v1701 = 0u;
    uint v1702 = 0u;
    uint v1704 = 0u;
    uint v1706 = 0u;
    uint v1711 = 0u;
    uint v1715 = 0u;
    uint v1723 = 0u;
    uint v1725 = 0u;
    uint v1727 = 0u;
    uint v1732 = 0u;
    uint v1738 = 0u;
    uint v1739 = 0u;
    uint v1745 = 0u;
    bool v1750 = false;
    bool v1751 = false;
    uint v1762 = 0u;
    uint v1764 = 0u;
    uint v1765 = 0u;
    uint v1771 = 0u;
    bool v1772 = false;
    uint v1773 = 0u;
    uint v1781 = 0u;
    uint v1787 = 0u;
    uint v1788 = 0u;
    uint v1796 = 0u;
    float v1802 = 0.0f;
    float v1803 = 0.0f;
    float v1804 = 0.0f;
    uint v1807 = 0u;
    uint v1811 = 0u;
    uint v1819 = 0u;
    uint v1825 = 0u;
    uint v1826 = 0u;
    uint v1834 = 0u;
    float v1840 = 0.0f;
    uint v1841 = 0u;
    uint v1849 = 0u;
    uint v1855 = 0u;
    uint v1856 = 0u;
    uint v1864 = 0u;
    float v1870 = 0.0f;
    float v1871 = 0.0f;
    uint v1872 = 0u;
    uint v1880 = 0u;
    uint v1886 = 0u;
    uint v1887 = 0u;
    uint v1895 = 0u;
    float v1901 = 0.0f;
    uint v1902 = 0u;
    uint v1910 = 0u;
    uint v1916 = 0u;
    uint v1917 = 0u;
    uint v1925 = 0u;
    float v1931 = 0.0f;
    uint v1932 = 0u;
    float v1933 = 0.0f;
    uint v1934 = 0u;
    uint v1942 = 0u;
    uint v1948 = 0u;
    uint v1949 = 0u;
    uint v1957 = 0u;
    float v1963 = 0.0f;
    uint v1964 = 0u;
    uint v1972 = 0u;
    uint v1978 = 0u;
    uint v1979 = 0u;
    uint v1987 = 0u;
    float v1993 = 0.0f;
    uint v1994 = 0u;
    uint v2002 = 0u;
    uint v2008 = 0u;
    uint v2009 = 0u;
    uint v2017 = 0u;
    uint v2054 = 0u;
    uint v2056 = 0u;
    uint v2058 = 0u;
    uint v2060 = 0u;
    uint v2062 = 0u;
    uint v2064 = 0u;
    uint v2066 = 0u;
    uint v2067 = 0u;
    uint v2068 = 0u;
    uint v2069 = 0u;
    uint v2070 = 0u;
    uint v2071 = 0u;
    uint v2072 = 0u;
    uint v2076 = 0u;
    uint v2079 = 0u;
    uint v2082 = 0u;
    uint v2109 = 0u;
    uint v2112 = 0u;
    uint v2113 = 0u;
    uint v2114 = 0u;
    uint v2115 = 0u;
    uint v2116 = 0u;
    uint v2117 = 0u;
    uint v2118 = 0u;
    uint v2119 = 0u;
    uint v2120 = 0u;
    uint v2121 = 0u;
    uint v2122 = 0u;
    uint v2123 = 0u;
    uint v2124 = 0u;
    uint v2125 = 0u;
    uint v2127 = 0u;
    uint v2128 = 0u;
    uint v2129 = 0u;
    uint v2130 = 0u;
    uint v2131 = 0u;
    uint v2132 = 0u;
    uint v2133 = 0u;
    uint v2134 = 0u;
    uint v2135 = 0u;
    uint v2136 = 0u;
    uint v2137 = 0u;
    uint v2138 = 0u;
    uint v2139 = 0u;
    uint v2140 = 0u;
    float v2146 = 0.0f;
    uint v2158 = 0u;
    float v2161 = 0.0f;
    uint v2166 = 0u;
    uint v2172 = 0u;
    uint v2183 = 0u;
    uint v2194 = 0u;
    uint v2196 = 0u;
    bool v2201 = false;
    uint v2207 = 0u;
    bool v2212 = false;
    uint v2213 = 0u;
    uint v2216 = 0u;
    uint v2218 = 0u;
    uint v2224 = 0u;
    uint v2225 = 0u;
    uint v2233 = 0u;
    uint v2241 = 0u;
    uint v2245 = 0u;
    uint v2246 = 0u;
    uint v2249 = 0u;
    uint v2255 = 0u;
    uint v2256 = 0u;
    uint v2264 = 0u;
    uint v2289 = 0u;
    uint v2294 = 0u;
    uint v2300 = 0u;
    uint v2301 = 0u;
    uint v2309 = 0u;
    uint v2317 = 0u;
    uint v2320 = 0u;
    uint v2323 = 0u;
    uint v2328 = 0u;
    uint v2329 = 0u;
    uint v2333 = 0u;
    bool v2334 = false;
    uint v2337 = 0u;
    bool v2338 = false;
    bool v2346 = false;
    uint v2349 = 0u;
    uint v2352 = 0u;
    uint v2358 = 0u;
    uint v2359 = 0u;
    uint v2367 = 0u;
    uint v2375 = 0u;
    uint v2378 = 0u;
    uint v2379 = 0u;
    uint v2380 = 0u;
    uint v2382 = 0u;
    uint v2383 = 0u;
    uint v2384 = 0u;
    uint v2388 = 0u;
    uint v2389 = 0u;
    uint v2390 = 0u;
    uint v2392 = 0u;
    uint v2393 = 0u;
    uint v2394 = 0u;
    uint v2396 = 0u;
    uint v2398 = 0u;
    uint v2399 = 0u;
    uint v2400 = 0u;
    uint v2402 = 0u;
    uint v2403 = 0u;
    uint v2404 = 0u;
    uint v2405 = 0u;
    uint v2406 = 0u;
    uint v2407 = 0u;
    uint v2409 = 0u;
    uint v2410 = 0u;
    uint v2411 = 0u;
    uint v2412 = 0u;
    uint v2413 = 0u;
    uint v2414 = 0u;
    uint v2415 = 0u;
    uint v2416 = 0u;
    uint v2419 = 0u;
    uint v2420 = 0u;
    uint v2421 = 0u;
    uint v2422 = 0u;
    uint v2423 = 0u;
    uint v2424 = 0u;
    uint v2425 = 0u;
    uint v2426 = 0u;
    uint v2427 = 0u;
    uint v2428 = 0u;
    uint v2456 = 0u;
    uint v2458 = 0u;
    uint v2460 = 0u;
    uint v2462 = 0u;
    uint v2492 = 0u;
    uint v2494 = 0u;
    uint v2495 = 0u;
    uint v2497 = 0u;
    uint v2498 = 0u;
    uint v2499 = 0u;
    uint v2500 = 0u;
    uint v2503 = 0u;
    uint v2505 = 0u;
    uint v2507 = 0u;
    uint v2508 = 0u;
    uint v2509 = 0u;
    uint v2510 = 0u;
    uint v2511 = 0u;
    uint v2512 = 0u;
    uint v2514 = 0u;
    uint v2515 = 0u;
    uint v2516 = 0u;
    uint v2517 = 0u;
    uint v2518 = 0u;
    uint v2519 = 0u;
    uint v2520 = 0u;
    uint v2521 = 0u;
    uint v2522 = 0u;
    uint v2523 = 0u;
    uint v2524 = 0u;
    uint v2525 = 0u;
    uint v2526 = 0u;
    uint v2527 = 0u;
    uint v2528 = 0u;
    uint v2529 = 0u;
    uint v2530 = 0u;
    uint v2531 = 0u;
    uint v2532 = 0u;
    uint v2533 = 0u;
    uint v2534 = 0u;
    uint v2535 = 0u;
    uint v2536 = 0u;
    uint v2537 = 0u;
    uint v2538 = 0u;
    uint v2539 = 0u;
    uint v2540 = 0u;
    uint v2541 = 0u;
    uint v2542 = 0u;
    uint v2543 = 0u;
    uint v2544 = 0u;
    uint v2545 = 0u;
    uint v2548 = 0u;
    float v2552 = 0.0f;
    uint v2555 = 0u;
    bool v2557 = false;
    bool v2559 = false;
    bool v2561 = false;
    uint v2568 = 0u;
    uint v2571 = 0u;
    uint v2575 = 0u;
    bool v2578 = false;
    uint v2579 = 0u;
    uint v2582 = 0u;
    uint v2584 = 0u;
    uint v2590 = 0u;
    uint v2591 = 0u;
    uint v2599 = 0u;
    uint v2607 = 0u;
    bool v2611 = false;
    uint v2613 = 0u;
    uint v2614 = 0u;
    uint v2617 = 0u;
    uint v2623 = 0u;
    uint v2624 = 0u;
    uint v2632 = 0u;
    uint v2659 = 0u;
    uint v2664 = 0u;
    uint v2670 = 0u;
    uint v2671 = 0u;
    uint v2679 = 0u;
    uint v2687 = 0u;
    uint v2690 = 0u;
    uint v2691 = 0u;
    uint v2694 = 0u;
    uint v2700 = 0u;
    uint v2701 = 0u;
    uint v2704 = 0u;
    uint v2710 = 0u;
    uint v2711 = 0u;
    uint v2719 = 0u;
    uint v2747 = 0u;
    uint v2752 = 0u;
    uint v2758 = 0u;
    uint v2759 = 0u;
    uint v2767 = 0u;
    uint v2775 = 0u;
    uint v2778 = 0u;
    uint v2779 = 0u;
    uint v2783 = 0u;
    uint v2784 = 0u;
    uint v2795 = 0u;
    uint v2801 = 0u;
    uint v2802 = 0u;
    uint v2810 = 0u;
    uint v2818 = 0u;
    uint v2820 = 0u;
    uint v2822 = 0u;
    bool v2823 = false;
    uint v2826 = 0u;
    uint v2832 = 0u;
    uint v2833 = 0u;
    uint v2841 = 0u;
    uint v2875 = 0u;
    uint v2889 = 0u;
    uint v2895 = 0u;
    uint v2896 = 0u;
    uint v2904 = 0u;
    uint v2911 = 0u;
    uint v2914 = 0u;
    uint v2917 = 0u;
    uint v2921 = 0u;
    uint v2924 = 0u;
    uint v2925 = 0u;
    uint v2926 = 0u;
    uint v2927 = 0u;
    uint v2934 = 0u;
    uint v2935 = 0u;
    uint v2936 = 0u;
    uint v2937 = 0u;
    uint v2938 = 0u;
    uint v2939 = 0u;
    uint v2940 = 0u;
    uint v2941 = 0u;
    uint v2942 = 0u;
    uint v2943 = 0u;
    uint v2944 = 0u;
    uint v2945 = 0u;
    uint v2946 = 0u;
    uint v2947 = 0u;
    uint v2948 = 0u;
    uint v2949 = 0u;
    uint v2950 = 0u;
    uint v2951 = 0u;
    uint v2952 = 0u;
    uint v2953 = 0u;
    uint v2955 = 0u;
    uint v2956 = 0u;
    uint v2957 = 0u;
    uint v2958 = 0u;
    uint v2959 = 0u;
    uint v2960 = 0u;
    uint v2961 = 0u;
    uint v2962 = 0u;
    uint v2963 = 0u;
    uint v2964 = 0u;
    uint v2965 = 0u;
    uint v2966 = 0u;
    uint v2967 = 0u;
    uint v2968 = 0u;
    uint v2969 = 0u;
    uint v2970 = 0u;
    uint v2971 = 0u;
    uint v2972 = 0u;
    uint v2973 = 0u;
    uint v2974 = 0u;
    uint v2975 = 0u;
    uint v2976 = 0u;
    uint v3011 = 0u;
    uint v3033 = 0u;
    uint v3055 = 0u;
    uint v3081 = 0u;
    float v3082 = 0.0f;
    uint v3083 = 0u;
    float v3084 = 0.0f;
    uint v3085 = 0u;
    float v3086 = 0.0f;
    uint v3087 = 0u;
    uint v3088 = 0u;
    uint v3096 = 0u;
    uint v3098 = 0u;
    uint v3099 = 0u;
    uint v3104 = 0u;
    uint v3111 = 0u;
    uint v3119 = 0u;
    uint v3123 = 0u;
    uint v3126 = 0u;
    uint v3127 = 0u;
    uint v3129 = 0u;
    uint v3131 = 0u;
    uint v3132 = 0u;
    uint v3133 = 0u;
    uint v3134 = 0u;
    uint v3135 = 0u;
    uint v3136 = 0u;
    uint v3137 = 0u;
    uint v3138 = 0u;
    uint v3139 = 0u;
    uint v3140 = 0u;
    uint v3141 = 0u;
    uint v3142 = 0u;
    uint v3143 = 0u;
    uint v3144 = 0u;
    uint v3145 = 0u;
    uint v3146 = 0u;
    uint v3147 = 0u;
    uint v3148 = 0u;
    uint v3149 = 0u;
    uint v3150 = 0u;
    uint v3151 = 0u;
    uint v3152 = 0u;
    uint v3153 = 0u;
    uint v3154 = 0u;
    uint v3155 = 0u;
    uint v3156 = 0u;
    uint v3157 = 0u;
    uint v3158 = 0u;
    uint v3159 = 0u;
    uint v3160 = 0u;
    uint v3161 = 0u;
    uint v3162 = 0u;
    uint v3163 = 0u;
    uint v3164 = 0u;
    uint v3165 = 0u;
    uint v3166 = 0u;
    uint v3167 = 0u;
    uint v3168 = 0u;
    uint v3169 = 0u;
    uint v3170 = 0u;
    uint v3171 = 0u;
    uint v3177 = 0u;
    uint v3180 = 0u;
    uint v3190 = 0u;
    uint v3198 = 0u;
    uint v3201 = 0u;
    uint v3203 = 0u;
    uint v3211 = 0u;
    uint v3213 = 0u;
    uint v3214 = 0u;
    uint v3218 = 0u;
    uint v3219 = 0u;
    uint v3222 = 0u;
    uint v3224 = 0u;
    uint v3230 = 0u;
    uint v3231 = 0u;
    uint v3239 = 0u;
    uint v3246 = 0u;
    uint v3249 = 0u;
    uint v3255 = 0u;
    uint v3256 = 0u;
    uint v3264 = 0u;
    uint v3274 = 0u;
    uint v3276 = 0u;
    uint v3277 = 0u;
    uint v3281 = 0u;
    uint v3284 = 0u;
    uint v3289 = 0u;
    uint v3295 = 0u;
    uint v3296 = 0u;
    uint v3304 = 0u;
    uint v3311 = 0u;
    uint v3320 = 0u;
    uint v3323 = 0u;
    uint v3330 = 0u;
    uint v3338 = 0u;
    uint v3342 = 0u;
    uint v3345 = 0u;
    uint v3348 = 0u;
    uint v3355 = 0u;
    uint v3363 = 0u;
    uint v3367 = 0u;
    uint v3370 = 0u;
    uint v3377 = 0u;
    uint v3386 = 0u;
    uint v3392 = 0u;
    uint v3393 = 0u;
    uint v3401 = 0u;
    uint v3408 = 0u;
    uint v3411 = 0u;
    uint v3413 = 0u;
    uint v3414 = 0u;
    uint v3415 = 0u;
    uint v3416 = 0u;
    uint v3419 = 0u;
    uint v3420 = 0u;
    uint v3421 = 0u;
    uint v3422 = 0u;
    uint v3423 = 0u;
    uint v3424 = 0u;
    uint v3425 = 0u;
    uint v3429 = 0u;
    uint v3430 = 0u;
    uint v3431 = 0u;
    uint v3432 = 0u;
    uint v3433 = 0u;
    uint v3434 = 0u;
    uint v3435 = 0u;
    uint v3436 = 0u;
    uint v3437 = 0u;
    float v3441 = 0.0f;
    float v3442 = 0.0f;
    uint64_t v3444 = 0ull;
    float v3449 = 0.0f;
    float v3450 = 0.0f;
    uint v3451 = 0u;
    float v3452 = 0.0f;
    float v3453 = 0.0f;
    uint v3454 = 0u;
    float v3458 = 0.0f;
    float v3459 = 0.0f;
    float v3460 = 0.0f;
    float v3461 = 0.0f;
    uint v3473 = 0u;
    uint v3475 = 0u;
    uint v3480 = 0u;
    uint v3486 = 0u;
    uint v3487 = 0u;
    bool v3494 = false;
    uint v3496 = 0u;
    uint v3500 = 0u;
    uint v3501 = 0u;
    bool v3504 = false;
    uint v3659 = 0u;
    uint v3661 = 0u;
    uint v3663 = 0u;
    uint v3665 = 0u;
    uint v3669 = 0u;
    uint v3671 = 0u;
    uint v3673 = 0u;
    uint v3675 = 0u;
    float v3708 = 0.0f;
    float v3710 = 0.0f;
    float v3711 = 0.0f;
    float v3713 = 0.0f;
    float v3714 = 0.0f;
    float v3716 = 0.0f;
    float v3717 = 0.0f;
    float v3719 = 0.0f;
    float v3720 = 0.0f;
    float v3722 = 0.0f;
    float v3723 = 0.0f;
    float v3725 = 0.0f;
    float v3726 = 0.0f;
    float v3728 = 0.0f;
    float v3729 = 0.0f;
    float v3731 = 0.0f;
    float v3732 = 0.0f;
    float v3734 = 0.0f;
    float v3735 = 0.0f;
    float v3737 = 0.0f;
    float v3738 = 0.0f;
    float v3740 = 0.0f;
    float v3741 = 0.0f;
    float v3743 = 0.0f;
    float v3747 = 0.0f;
    float v3748 = 0.0f;
    float v3749 = 0.0f;
    float v3750 = 0.0f;
    float v3753 = 0.0f;
    float v3754 = 0.0f;
    float v3755 = 0.0f;
    float v3756 = 0.0f;
    float v3759 = 0.0f;
    float v3760 = 0.0f;
    float v3761 = 0.0f;
    float v3762 = 0.0f;
    uint v3763 = 0u;
    uint v3771 = 0u;
    uint v3777 = 0u;
    uint v3778 = 0u;
    bool v3785 = false;
    uint v3787 = 0u;
    float v3793 = 0.0f;
    float v3794 = 0.0f;
    float v3795 = 0.0f;
    float v3796 = 0.0f;
    float v3799 = 0.0f;
    float v3800 = 0.0f;
    float v3801 = 0.0f;
    float v3802 = 0.0f;
    float v3805 = 0.0f;
    float v3806 = 0.0f;
    float v3807 = 0.0f;
    float v3808 = 0.0f;
    bool v3810 = false;
    float v3811 = 0.0f;
    float v3812 = 0.0f;
    float v3813 = 0.0f;
    float v3814 = 0.0f;
    float v3815 = 0.0f;
    float v3816 = 0.0f;
    float v3817 = 0.0f;
    float v3818 = 0.0f;
    float v3819 = 0.0f;
    float v3820 = 0.0f;
    float v3821 = 0.0f;
    float v3822 = 0.0f;
    float v3823 = 0.0f;
    float v3824 = 0.0f;
    float v3825 = 0.0f;
    float v3826 = 0.0f;
    float v3827 = 0.0f;
    float v3828 = 0.0f;
    float v3829 = 0.0f;
    float v3830 = 0.0f;
    float v3831 = 0.0f;
    float v3832 = 0.0f;
    float v3833 = 0.0f;
    float v3834 = 0.0f;
    uint v3998 = 0u;
    uint v4003 = 0u;
    uint v4005 = 0u;
    uint v4006 = 0u;
    uint v4008 = 0u;
    uint v4009 = 0u;
    uint v4010 = 0u;
    uint v4011 = 0u;
    uint v4012 = 0u;
    bool v4031 = false;
    uint v4032 = 0u;
    uint v4033 = 0u;
    uint v4034 = 0u;
    uint v4039 = 0u;
    uint v4045 = 0u;
    uint v4046 = 0u;
    uint v4054 = 0u;
    uint v4061 = 0u;
    uint v4063 = 0u;
    uint v4065 = 0u;
    uint v4067 = 0u;
    uint v4068 = 0u;
    uint v4069 = 0u;
    uint v4070 = 0u;
    uint v4071 = 0u;
    uint v4072 = 0u;
    uint v4073 = 0u;
    uint v4075 = 0u;
    uint v4076 = 0u;
    uint v4077 = 0u;
    uint v4078 = 0u;
    uint v4079 = 0u;
    uint v4080 = 0u;
    uint v4081 = 0u;
    uint v4082 = 0u;
    uint v4083 = 0u;
    uint v4084 = 0u;
    uint v4085 = 0u;
    uint v4086 = 0u;
    uint v4088 = 0u;
    uint v4090 = 0u;
    uint v4095 = 0u;
    uint v4099 = 0u;
    uint v4107 = 0u;
    uint v4109 = 0u;
    uint v4111 = 0u;
    uint v4116 = 0u;
    uint v4122 = 0u;
    uint v4123 = 0u;
    uint v4129 = 0u;
    bool v4134 = false;
    bool v4135 = false;
    uint v4140 = 0u;
    uint v4146 = 0u;
    uint v4153 = 0u;
    bool v4154 = false;
    uint v4156 = 0u;
    uint v4157 = 0u;
    uint v4165 = 0u;
    uint v4171 = 0u;
    uint v4172 = 0u;
    uint v4180 = 0u;
    float v4186 = 0.0f;
    float v4187 = 0.0f;
    float v4188 = 0.0f;
    uint v4191 = 0u;
    uint v4195 = 0u;
    uint v4203 = 0u;
    uint v4209 = 0u;
    uint v4210 = 0u;
    uint v4218 = 0u;
    float v4224 = 0.0f;
    uint v4225 = 0u;
    uint v4233 = 0u;
    uint v4239 = 0u;
    uint v4240 = 0u;
    uint v4248 = 0u;
    float v4254 = 0.0f;
    uint v4255 = 0u;
    uint v4263 = 0u;
    uint v4269 = 0u;
    uint v4270 = 0u;
    uint v4278 = 0u;
    float v4284 = 0.0f;
    uint v4285 = 0u;
    uint v4293 = 0u;
    uint v4299 = 0u;
    uint v4300 = 0u;
    uint v4308 = 0u;
    float v4314 = 0.0f;
    uint v4315 = 0u;
    uint v4323 = 0u;
    uint v4329 = 0u;
    uint v4330 = 0u;
    uint v4338 = 0u;
    float v4344 = 0.0f;
    float v4345 = 0.0f;
    uint v4346 = 0u;
    uint v4354 = 0u;
    uint v4360 = 0u;
    uint v4361 = 0u;
    uint v4369 = 0u;
    float v4375 = 0.0f;
    uint v4376 = 0u;
    uint v4384 = 0u;
    uint v4390 = 0u;
    uint v4391 = 0u;
    uint v4399 = 0u;
    float v4405 = 0.0f;
    uint v4406 = 0u;
    uint v4414 = 0u;
    uint v4420 = 0u;
    uint v4421 = 0u;
    uint v4429 = 0u;
    uint v4466 = 0u;
    uint v4468 = 0u;
    uint v4470 = 0u;
    uint v4472 = 0u;
    uint v4474 = 0u;
    uint v4476 = 0u;
    uint v4478 = 0u;
    uint v4479 = 0u;
    uint v4480 = 0u;
    uint v4481 = 0u;
    uint v4482 = 0u;
    uint v4483 = 0u;
    uint v4486 = 0u;
    uint v4490 = 0u;
    uint v4493 = 0u;
    uint v4520 = 0u;
    uint v4523 = 0u;
    uint v4524 = 0u;
    uint v4525 = 0u;
    uint v4526 = 0u;
    uint v4527 = 0u;
    uint v4528 = 0u;
    uint v4529 = 0u;
    uint v4530 = 0u;
    uint v4531 = 0u;
    uint v4532 = 0u;
    uint v4533 = 0u;
    uint v4534 = 0u;
    uint v4535 = 0u;
    uint v4537 = 0u;
    uint v4538 = 0u;
    uint v4539 = 0u;
    uint v4540 = 0u;
    uint v4541 = 0u;
    uint v4542 = 0u;
    uint v4543 = 0u;
    uint v4544 = 0u;
    uint v4545 = 0u;
    uint v4546 = 0u;
    uint v4547 = 0u;
    uint v4548 = 0u;
    uint v4549 = 0u;
    float v4555 = 0.0f;
    float v4570 = 0.0f;
    uint v4575 = 0u;
    uint v4581 = 0u;
    uint v4592 = 0u;
    uint v4603 = 0u;
    uint v4605 = 0u;
    bool v4610 = false;
    uint v4616 = 0u;
    uint v4620 = 0u;
    bool v4621 = false;
    uint v4622 = 0u;
    uint v4625 = 0u;
    uint v4627 = 0u;
    uint v4633 = 0u;
    uint v4634 = 0u;
    uint v4642 = 0u;
    uint v4650 = 0u;
    bool v4652 = false;
    uint v4654 = 0u;
    uint v4655 = 0u;
    uint v4658 = 0u;
    uint v4664 = 0u;
    uint v4665 = 0u;
    uint v4673 = 0u;
    uint v4683 = 0u;
    uint v4685 = 0u;
    uint v4698 = 0u;
    uint v4703 = 0u;
    uint v4709 = 0u;
    uint v4710 = 0u;
    uint v4718 = 0u;
    uint v4726 = 0u;
    uint v4729 = 0u;
    uint v4730 = 0u;
    uint v4731 = 0u;
    uint v4732 = 0u;
    uint v4734 = 0u;
    uint v4739 = 0u;
    bool v4741 = false;
    uint v4744 = 0u;
    bool v4745 = false;
    uint v4748 = 0u;
    bool v4749 = false;
    bool v4757 = false;
    uint v4760 = 0u;
    uint v4763 = 0u;
    uint v4769 = 0u;
    uint v4770 = 0u;
    uint v4778 = 0u;
    uint v4786 = 0u;
    uint v4789 = 0u;
    uint v4790 = 0u;
    uint v4791 = 0u;
    uint v4793 = 0u;
    uint v4794 = 0u;
    uint v4795 = 0u;
    uint v4796 = 0u;
    uint v4797 = 0u;
    uint v4799 = 0u;
    uint v4801 = 0u;
    uint v4810 = 0u;
    uint v4811 = 0u;
    uint v4814 = 0u;
    uint v4820 = 0u;
    uint v4821 = 0u;
    uint v4829 = 0u;
    uint v4849 = 0u;
    uint v4860 = 0u;
    uint v4871 = 0u;
    uint v4877 = 0u;
    uint v4878 = 0u;
    uint v4886 = 0u;
    uint v4893 = 0u;
    uint v4896 = 0u;
    uint v4897 = 0u;
    uint v4901 = 0u;
    uint v4903 = 0u;
    uint v4905 = 0u;
    uint v4906 = 0u;
    uint v4907 = 0u;
    uint v4909 = 0u;
    uint v4910 = 0u;
    uint v4911 = 0u;
    uint v4912 = 0u;
    uint v4915 = 0u;
    uint v4916 = 0u;
    uint v4917 = 0u;
    uint v4918 = 0u;
    uint v4919 = 0u;
    uint v4920 = 0u;
    uint v4921 = 0u;
    uint v4923 = 0u;
    uint v4924 = 0u;
    uint v4925 = 0u;
    uint v4926 = 0u;
    uint v4927 = 0u;
    uint v4928 = 0u;
    uint v4929 = 0u;
    uint v4935 = 0u;
    uint v4940 = 0u;
    uint v4946 = 0u;
    uint v4947 = 0u;
    uint v4955 = 0u;
    uint v4964 = 0u;
    uint v4966 = 0u;
    uint v4967 = 0u;
    uint v4970 = 0u;
    uint v4971 = 0u;
    uint v4972 = 0u;
    uint v4973 = 0u;
    uint v4974 = 0u;
    uint v4975 = 0u;
    uint v4976 = 0u;
    uint v4978 = 0u;
    uint v4979 = 0u;
    uint v4980 = 0u;
    uint v4981 = 0u;
    uint v4982 = 0u;
    uint v4983 = 0u;
    uint v4984 = 0u;
    uint v4985 = 0u;
    uint v4995 = 0u;
    uint v4996 = 0u;
    uint v4998 = 0u;
    uint v4999 = 0u;
    uint v5000 = 0u;
    uint v5001 = 0u;
    uint v5002 = 0u;
    uint v5003 = 0u;
    uint v5005 = 0u;
    uint v5006 = 0u;
    uint v5007 = 0u;
    uint v5008 = 0u;
    uint v5009 = 0u;
    uint v5010 = 0u;
    uint v5011 = 0u;
    uint v5012 = 0u;
    uint v5013 = 0u;
    uint v5014 = 0u;
    uint v5015 = 0u;
    uint v5016 = 0u;
    uint v5017 = 0u;
    uint v5018 = 0u;
    uint v5019 = 0u;
    uint v5022 = 0u;
    uint v5023 = 0u;
    uint v5024 = 0u;
    uint v5025 = 0u;
    uint v5026 = 0u;
    uint v5027 = 0u;
    uint v5028 = 0u;
    uint v5029 = 0u;
    uint v5030 = 0u;
    uint v5031 = 0u;
    uint v5032 = 0u;
    uint v5033 = 0u;
    uint v5034 = 0u;
    uint v5035 = 0u;
    uint v5036 = 0u;
    uint v5037 = 0u;
    uint v5051 = 0u;
    uint v5065 = 0u;
    uint v5067 = 0u;
    uint v5069 = 0u;
    uint v5071 = 0u;
    uint v5082 = 0u;
    uint v5101 = 0u;
    uint v5103 = 0u;
    uint v5104 = 0u;
    uint v5106 = 0u;
    uint v5107 = 0u;
    uint v5108 = 0u;
    uint v5109 = 0u;
    uint v5110 = 0u;
    uint v5113 = 0u;
    uint v5115 = 0u;
    uint v5117 = 0u;
    uint v5118 = 0u;
    uint v5119 = 0u;
    uint v5120 = 0u;
    uint v5121 = 0u;
    uint v5122 = 0u;
    uint v5123 = 0u;
    uint v5125 = 0u;
    uint v5126 = 0u;
    uint v5127 = 0u;
    uint v5128 = 0u;
    uint v5129 = 0u;
    uint v5130 = 0u;
    uint v5131 = 0u;
    uint v5132 = 0u;
    uint v5133 = 0u;
    uint v5134 = 0u;
    uint v5135 = 0u;
    uint v5136 = 0u;
    uint v5137 = 0u;
    uint v5138 = 0u;
    uint v5139 = 0u;
    uint v5140 = 0u;
    uint v5141 = 0u;
    uint v5142 = 0u;
    uint v5143 = 0u;
    uint v5144 = 0u;
    uint v5145 = 0u;
    uint v5146 = 0u;
    uint v5147 = 0u;
    uint v5148 = 0u;
    uint v5149 = 0u;
    uint v5150 = 0u;
    uint v5151 = 0u;
    uint v5152 = 0u;
    uint v5153 = 0u;
    uint v5154 = 0u;
    uint v5155 = 0u;
    uint v5156 = 0u;
    uint v5157 = 0u;
    uint v5158 = 0u;
    uint v5159 = 0u;
    uint v5160 = 0u;
    uint v5161 = 0u;
    uint v5162 = 0u;
    uint v5163 = 0u;
    uint v5166 = 0u;
    uint v5172 = 0u;
    uint v5175 = 0u;
    uint v5176 = 0u;
    uint v5192 = 0u;
    uint v5199 = 0u;
    uint v5202 = 0u;
    uint v5203 = 0u;
    float v5205 = 0.0f;
    uint v5207 = 0u;
    uint v5211 = 0u;
    uint v5219 = 0u;
    uint v5221 = 0u;
    uint v5222 = 0u;
    float v5223 = 0.0f;
    uint v5224 = 0u;
    float v5225 = 0.0f;
    uint v5226 = 0u;
    float v5227 = 0.0f;
    uint v5228 = 0u;
    uint v5233 = 0u;
    uint v5240 = 0u;
    uint v5248 = 0u;
    uint v5252 = 0u;
    uint v5255 = 0u;
    uint v5257 = 0u;
    uint v5258 = 0u;
    uint v5259 = 0u;
    uint v5260 = 0u;
    uint v5261 = 0u;
    uint v5262 = 0u;
    uint v5263 = 0u;
    uint v5264 = 0u;
    uint v5265 = 0u;
    uint v5266 = 0u;
    uint v5267 = 0u;
    uint v5268 = 0u;
    uint v5269 = 0u;
    uint v5270 = 0u;
    uint v5271 = 0u;
    uint v5272 = 0u;
    uint v5273 = 0u;
    uint v5274 = 0u;
    uint v5275 = 0u;
    uint v5276 = 0u;
    uint v5277 = 0u;
    uint v5278 = 0u;
    uint v5279 = 0u;
    uint v5280 = 0u;
    uint v5281 = 0u;
    uint v5282 = 0u;
    uint v5283 = 0u;
    uint v5284 = 0u;
    uint v5285 = 0u;
    uint v5286 = 0u;
    uint v5287 = 0u;
    uint v5288 = 0u;
    uint v5289 = 0u;
    uint v5290 = 0u;
    uint v5291 = 0u;
    uint v5292 = 0u;
    uint v5298 = 0u;
    uint v5301 = 0u;
    uint v5311 = 0u;
    uint v5319 = 0u;
    uint v5322 = 0u;
    uint v5324 = 0u;
    uint v5332 = 0u;
    uint v5334 = 0u;
    uint v5335 = 0u;
    uint v5339 = 0u;
    uint v5340 = 0u;
    uint v5343 = 0u;
    uint v5345 = 0u;
    uint v5351 = 0u;
    uint v5352 = 0u;
    uint v5360 = 0u;
    uint v5367 = 0u;
    uint v5370 = 0u;
    uint v5376 = 0u;
    uint v5377 = 0u;
    uint v5385 = 0u;
    uint v5395 = 0u;
    uint v5397 = 0u;
    uint v5398 = 0u;
    uint v5402 = 0u;
    uint v5410 = 0u;
    uint v5416 = 0u;
    uint v5417 = 0u;
    uint v5425 = 0u;
    uint v5432 = 0u;
    uint v5441 = 0u;
    uint v5444 = 0u;
    uint v5451 = 0u;
    uint v5459 = 0u;
    uint v5463 = 0u;
    uint v5466 = 0u;
    uint v5469 = 0u;
    uint v5476 = 0u;
    uint v5484 = 0u;
    uint v5488 = 0u;
    uint v5491 = 0u;
    uint v5498 = 0u;
    uint v5507 = 0u;
    uint v5513 = 0u;
    uint v5514 = 0u;
    uint v5522 = 0u;
    uint v5529 = 0u;
    uint v5532 = 0u;
    uint v5534 = 0u;
    uint v5535 = 0u;
    uint v5536 = 0u;
    uint v5539 = 0u;
    uint v5540 = 0u;
    uint v5541 = 0u;
    uint v5542 = 0u;
    uint v5543 = 0u;
    uint v5544 = 0u;
    uint v5548 = 0u;
    uint v5549 = 0u;
    uint v5550 = 0u;
    uint v5551 = 0u;
    uint v5552 = 0u;
    uint v5553 = 0u;
    uint v5554 = 0u;
    uint v5555 = 0u;
    uint v5556 = 0u;
    float v5560 = 0.0f;
    float v5561 = 0.0f;
    uint64_t v5563 = 0ull;
    float v5568 = 0.0f;
    float v5569 = 0.0f;
    uint v5570 = 0u;
    float v5571 = 0.0f;
    float v5572 = 0.0f;
    uint v5573 = 0u;
    float v5577 = 0.0f;
    float v5578 = 0.0f;
    float v5579 = 0.0f;
    float v5580 = 0.0f;
    uint v5592 = 0u;
    uint v5594 = 0u;
    uint v5599 = 0u;
    uint v5605 = 0u;
    uint v5606 = 0u;
    bool v5613 = false;
    uint v5615 = 0u;
    uint v5619 = 0u;
    uint v5620 = 0u;
    bool v5623 = false;
    uint v5778 = 0u;
    uint v5780 = 0u;
    uint v5782 = 0u;
    uint v5784 = 0u;
    uint v5788 = 0u;
    uint v5790 = 0u;
    uint v5792 = 0u;
    uint v5794 = 0u;
    float v5827 = 0.0f;
    float v5829 = 0.0f;
    float v5830 = 0.0f;
    float v5832 = 0.0f;
    float v5833 = 0.0f;
    float v5835 = 0.0f;
    float v5836 = 0.0f;
    float v5838 = 0.0f;
    float v5839 = 0.0f;
    float v5841 = 0.0f;
    float v5842 = 0.0f;
    float v5844 = 0.0f;
    float v5845 = 0.0f;
    float v5847 = 0.0f;
    float v5848 = 0.0f;
    float v5850 = 0.0f;
    float v5851 = 0.0f;
    float v5853 = 0.0f;
    float v5854 = 0.0f;
    float v5856 = 0.0f;
    float v5857 = 0.0f;
    float v5859 = 0.0f;
    float v5860 = 0.0f;
    float v5862 = 0.0f;
    float v5866 = 0.0f;
    float v5867 = 0.0f;
    float v5868 = 0.0f;
    float v5869 = 0.0f;
    float v5872 = 0.0f;
    float v5873 = 0.0f;
    float v5874 = 0.0f;
    float v5875 = 0.0f;
    float v5878 = 0.0f;
    float v5879 = 0.0f;
    float v5880 = 0.0f;
    float v5881 = 0.0f;
    uint v5882 = 0u;
    uint v5890 = 0u;
    uint v5896 = 0u;
    uint v5897 = 0u;
    bool v5904 = false;
    uint v5906 = 0u;
    float v5912 = 0.0f;
    float v5913 = 0.0f;
    float v5914 = 0.0f;
    float v5915 = 0.0f;
    float v5918 = 0.0f;
    float v5919 = 0.0f;
    float v5920 = 0.0f;
    float v5921 = 0.0f;
    float v5924 = 0.0f;
    float v5925 = 0.0f;
    float v5926 = 0.0f;
    float v5927 = 0.0f;
    bool v5929 = false;
    float v5930 = 0.0f;
    float v5931 = 0.0f;
    float v5932 = 0.0f;
    float v5933 = 0.0f;
    float v5934 = 0.0f;
    float v5935 = 0.0f;
    float v5936 = 0.0f;
    float v5937 = 0.0f;
    float v5938 = 0.0f;
    float v5939 = 0.0f;
    float v5940 = 0.0f;
    float v5941 = 0.0f;
    float v5942 = 0.0f;
    float v5943 = 0.0f;
    float v5944 = 0.0f;
    float v5945 = 0.0f;
    float v5946 = 0.0f;
    float v5947 = 0.0f;
    float v5948 = 0.0f;
    float v5949 = 0.0f;
    float v5950 = 0.0f;
    float v5951 = 0.0f;
    float v5952 = 0.0f;
    float v5953 = 0.0f;
    uint v6117 = 0u;
    uint v6122 = 0u;
    uint v6124 = 0u;
    uint v6125 = 0u;
    uint v6127 = 0u;
    uint v6128 = 0u;
    uint v6129 = 0u;
    uint v6130 = 0u;
    uint v6131 = 0u;
    bool v6150 = false;
    uint v6151 = 0u;
    uint v6152 = 0u;
    uint v6153 = 0u;
    uint v6158 = 0u;
    uint v6164 = 0u;
    uint v6165 = 0u;
    uint v6173 = 0u;
    uint v6180 = 0u;
    uint v6182 = 0u;
    uint v6184 = 0u;
    uint v6186 = 0u;
    uint v6187 = 0u;
    uint v6188 = 0u;
    uint v6189 = 0u;
    uint v6190 = 0u;
    uint v6191 = 0u;
    uint v6192 = 0u;
    uint v6194 = 0u;
    uint v6195 = 0u;
    uint v6196 = 0u;
    uint v6197 = 0u;
    uint v6198 = 0u;
    uint v6199 = 0u;
    uint v6200 = 0u;
    uint v6201 = 0u;
    uint v6202 = 0u;
    uint v6203 = 0u;
    uint v6204 = 0u;
    uint v6205 = 0u;
    uint v6207 = 0u;
    uint v6209 = 0u;
    uint v6214 = 0u;
    uint v6218 = 0u;
    uint v6226 = 0u;
    uint v6228 = 0u;
    uint v6230 = 0u;
    uint v6235 = 0u;
    uint v6241 = 0u;
    uint v6242 = 0u;
    uint v6248 = 0u;
    bool v6253 = false;
    bool v6254 = false;
    uint v6264 = 0u;
    uint v6266 = 0u;
    uint v6271 = 0u;
    bool v6273 = false;
    uint v6275 = 0u;
    uint v6276 = 0u;
    uint v6284 = 0u;
    uint v6290 = 0u;
    uint v6291 = 0u;
    uint v6299 = 0u;
    float v6305 = 0.0f;
    float v6306 = 0.0f;
    float v6307 = 0.0f;
    uint v6310 = 0u;
    uint v6314 = 0u;
    uint v6322 = 0u;
    uint v6328 = 0u;
    uint v6329 = 0u;
    uint v6337 = 0u;
    float v6343 = 0.0f;
    uint v6344 = 0u;
    uint v6352 = 0u;
    uint v6358 = 0u;
    uint v6359 = 0u;
    uint v6367 = 0u;
    float v6373 = 0.0f;
    uint v6374 = 0u;
    uint v6382 = 0u;
    uint v6388 = 0u;
    uint v6389 = 0u;
    uint v6397 = 0u;
    float v6403 = 0.0f;
    uint v6404 = 0u;
    uint v6412 = 0u;
    uint v6418 = 0u;
    uint v6419 = 0u;
    uint v6427 = 0u;
    float v6433 = 0.0f;
    uint v6434 = 0u;
    uint v6442 = 0u;
    uint v6448 = 0u;
    uint v6449 = 0u;
    uint v6457 = 0u;
    float v6463 = 0.0f;
    float v6464 = 0.0f;
    uint v6465 = 0u;
    uint v6473 = 0u;
    uint v6479 = 0u;
    uint v6480 = 0u;
    uint v6488 = 0u;
    float v6494 = 0.0f;
    uint v6495 = 0u;
    uint v6503 = 0u;
    uint v6509 = 0u;
    uint v6510 = 0u;
    uint v6518 = 0u;
    float v6524 = 0.0f;
    uint v6525 = 0u;
    uint v6533 = 0u;
    uint v6539 = 0u;
    uint v6540 = 0u;
    uint v6548 = 0u;
    uint v6585 = 0u;
    uint v6587 = 0u;
    uint v6589 = 0u;
    uint v6591 = 0u;
    uint v6593 = 0u;
    uint v6595 = 0u;
    uint v6597 = 0u;
    uint v6598 = 0u;
    uint v6599 = 0u;
    uint v6600 = 0u;
    uint v6601 = 0u;
    uint v6602 = 0u;
    uint v6605 = 0u;
    uint v6609 = 0u;
    uint v6612 = 0u;
    uint v6639 = 0u;
    uint v6642 = 0u;
    uint v6643 = 0u;
    uint v6644 = 0u;
    uint v6645 = 0u;
    uint v6646 = 0u;
    uint v6647 = 0u;
    uint v6648 = 0u;
    uint v6649 = 0u;
    uint v6650 = 0u;
    uint v6651 = 0u;
    uint v6652 = 0u;
    uint v6653 = 0u;
    uint v6654 = 0u;
    uint v6656 = 0u;
    uint v6657 = 0u;
    uint v6658 = 0u;
    uint v6659 = 0u;
    uint v6660 = 0u;
    uint v6661 = 0u;
    uint v6662 = 0u;
    uint v6663 = 0u;
    uint v6664 = 0u;
    uint v6665 = 0u;
    uint v6666 = 0u;
    uint v6667 = 0u;
    uint v6668 = 0u;
    float v6674 = 0.0f;
    float v6689 = 0.0f;
    uint v6694 = 0u;
    uint v6700 = 0u;
    uint v6711 = 0u;
    uint v6722 = 0u;
    uint v6724 = 0u;
    bool v6729 = false;
    uint v6735 = 0u;
    uint v6739 = 0u;
    bool v6740 = false;
    uint v6741 = 0u;
    uint v6744 = 0u;
    uint v6746 = 0u;
    uint v6752 = 0u;
    uint v6753 = 0u;
    uint v6761 = 0u;
    uint v6769 = 0u;
    uint v6773 = 0u;
    uint v6774 = 0u;
    uint v6777 = 0u;
    uint v6783 = 0u;
    uint v6784 = 0u;
    uint v6792 = 0u;
    uint v6817 = 0u;
    uint v6822 = 0u;
    uint v6828 = 0u;
    uint v6829 = 0u;
    uint v6837 = 0u;
    uint v6845 = 0u;
    uint v6848 = 0u;
    uint v6851 = 0u;
    uint v6856 = 0u;
    bool v6858 = false;
    bool v6862 = false;
    uint v6869 = 0u;
    uint v6873 = 0u;
    uint v6877 = 0u;
    uint v6880 = 0u;
    uint v6881 = 0u;
    uint v6883 = 0u;
    uint v6884 = 0u;
    uint v6890 = 0u;
    uint v6895 = 0u;
    uint v6901 = 0u;
    uint v6902 = 0u;
    uint v6910 = 0u;
    uint v6919 = 0u;
    uint v6921 = 0u;
    uint v6922 = 0u;
    uint v6925 = 0u;
    uint v6926 = 0u;
    uint v6927 = 0u;
    uint v6928 = 0u;
    uint v6930 = 0u;
    uint v6931 = 0u;
    uint v6932 = 0u;
    uint v6933 = 0u;
    uint v6943 = 0u;
    uint v6946 = 0u;
    uint v6947 = 0u;
    uint v6948 = 0u;
    uint v6949 = 0u;
    uint v6950 = 0u;
    uint v6951 = 0u;
    uint v6953 = 0u;
    uint v6954 = 0u;
    uint v6955 = 0u;
    uint v6956 = 0u;
    uint v6957 = 0u;
    uint v6958 = 0u;
    uint v6959 = 0u;
    uint v6960 = 0u;
    uint v6961 = 0u;
    uint v6962 = 0u;
    uint v6965 = 0u;
    uint v6966 = 0u;
    uint v6967 = 0u;
    uint v6968 = 0u;
    uint v6969 = 0u;
    uint v6970 = 0u;
    uint v6971 = 0u;
    uint v6972 = 0u;
    uint v6973 = 0u;
    uint v6974 = 0u;
    uint v6975 = 0u;
    uint v6989 = 0u;
    uint v6997 = 0u;
    uint v7003 = 0u;
    uint v7005 = 0u;
    uint v7007 = 0u;
    uint v7009 = 0u;
    uint v7020 = 0u;
    uint v7030 = 0u;
    uint v7039 = 0u;
    uint v7041 = 0u;
    uint v7042 = 0u;
    uint v7044 = 0u;
    uint v7045 = 0u;
    uint v7046 = 0u;
    uint v7047 = 0u;
    uint v7048 = 0u;
    uint v7049 = 0u;
    uint v7052 = 0u;
    uint v7054 = 0u;
    uint v7056 = 0u;
    uint v7057 = 0u;
    uint v7058 = 0u;
    uint v7059 = 0u;
    uint v7060 = 0u;
    uint v7061 = 0u;
    uint v7062 = 0u;
    uint v7064 = 0u;
    uint v7065 = 0u;
    uint v7066 = 0u;
    uint v7067 = 0u;
    uint v7068 = 0u;
    uint v7069 = 0u;
    uint v7070 = 0u;
    uint v7071 = 0u;
    uint v7072 = 0u;
    uint v7073 = 0u;
    uint v7074 = 0u;
    uint v7075 = 0u;
    uint v7076 = 0u;
    uint v7077 = 0u;
    uint v7078 = 0u;
    uint v7079 = 0u;
    uint v7080 = 0u;
    uint v7081 = 0u;
    uint v7082 = 0u;
    uint v7083 = 0u;
    uint v7084 = 0u;
    uint v7085 = 0u;
    uint v7086 = 0u;
    uint v7087 = 0u;
    uint v7088 = 0u;
    uint v7089 = 0u;
    uint v7090 = 0u;
    uint v7091 = 0u;
    uint v7092 = 0u;
    uint v7093 = 0u;
    uint v7094 = 0u;
    uint v7095 = 0u;
    uint v7096 = 0u;
    uint v7097 = 0u;
    uint v7100 = 0u;
    uint v7103 = 0u;
    uint v7105 = 0u;
    uint v7106 = 0u;
    uint v7107 = 0u;
    uint v7108 = 0u;
    uint v7109 = 0u;
    uint v7110 = 0u;
    uint v7111 = 0u;
    uint v7112 = 0u;
    uint v7113 = 0u;
    uint v7114 = 0u;
    uint v7115 = 0u;
    uint v7116 = 0u;
    uint v7117 = 0u;
    uint v7118 = 0u;
    uint v7119 = 0u;
    uint v7120 = 0u;
    uint v7121 = 0u;
    uint v7122 = 0u;
    uint v7123 = 0u;
    uint v7124 = 0u;
    float v7128 = 0.0f;
    uint v7130 = 0u;
    bool v7131 = false;
    bool v7133 = false;
    bool v7134 = false;
    bool v7135 = false;
    uint v7144 = 0u;
    uint v7149 = 0u;
    uint v7151 = 0u;
    uint v7153 = 0u;
    uint v7157 = 0u;
    bool v7160 = false;
    uint v7161 = 0u;
    uint v7164 = 0u;
    uint v7166 = 0u;
    uint v7172 = 0u;
    uint v7173 = 0u;
    uint v7181 = 0u;
    uint v7189 = 0u;
    bool v7191 = false;
    bool v7192 = false;
    uint v7195 = 0u;
    uint v7196 = 0u;
    uint v7199 = 0u;
    uint v7205 = 0u;
    uint v7206 = 0u;
    uint v7214 = 0u;
    uint v7241 = 0u;
    uint v7246 = 0u;
    uint v7252 = 0u;
    uint v7253 = 0u;
    uint v7261 = 0u;
    uint v7269 = 0u;
    uint v7272 = 0u;
    uint v7273 = 0u;
    uint v7274 = 0u;
    uint v7277 = 0u;
    uint v7278 = 0u;
    uint v7281 = 0u;
    uint v7287 = 0u;
    uint v7288 = 0u;
    uint v7296 = 0u;
    uint v7322 = 0u;
    uint v7327 = 0u;
    uint v7333 = 0u;
    uint v7334 = 0u;
    uint v7342 = 0u;
    uint v7350 = 0u;
    uint v7353 = 0u;
    uint v7354 = 0u;
    uint v7358 = 0u;
    uint v7366 = 0u;
    uint v7372 = 0u;
    uint v7373 = 0u;
    uint v7381 = 0u;
    uint v7389 = 0u;
    uint v7391 = 0u;
    uint v7392 = 0u;
    bool v7393 = false;
    uint v7396 = 0u;
    uint v7402 = 0u;
    uint v7403 = 0u;
    uint v7411 = 0u;
    uint v7440 = 0u;
    uint v7451 = 0u;
    uint v7457 = 0u;
    uint v7458 = 0u;
    uint v7466 = 0u;
    uint v7473 = 0u;
    uint v7476 = 0u;
    uint v7481 = 0u;
    uint v7484 = 0u;
    uint v7485 = 0u;
    uint v7488 = 0u;
    uint v7489 = 0u;
    uint v7490 = 0u;
    uint v7491 = 0u;
    uint v7492 = 0u;
    uint v7500 = 0u;
    uint v7501 = 0u;
    uint v7502 = 0u;
    uint v7503 = 0u;
    uint v7504 = 0u;
    uint v7505 = 0u;
    uint v7506 = 0u;
    uint v7507 = 0u;
    uint v7508 = 0u;
    uint v7509 = 0u;
    uint v7510 = 0u;
    uint v7511 = 0u;
    uint v7512 = 0u;
    uint v7513 = 0u;
    uint v7514 = 0u;
    uint v7515 = 0u;
    uint v7516 = 0u;
    uint v7517 = 0u;
    uint v7518 = 0u;
    uint v7519 = 0u;
    uint v7520 = 0u;
    uint v7521 = 0u;
    bool v7522 = false;
    bool v7523 = false;
    bool v7524 = false;
    uint v7529 = 0u;
    uint v7532 = 0u;
    uint v7533 = 0u;
    uint v7540 = 0u;
    uint v7547 = 0u;
    uint v7555 = 0u;
    uint v7559 = 0u;
    uint v7562 = 0u;
    uint v7576 = 0u;
    uint v7577 = 0u;
    uint v7581 = 0u;
    uint v7582 = 0u;
    uint v7583 = 0u;
    uint v7584 = 0u;
    uint v7585 = 0u;
    uint v7586 = 0u;
    uint v7587 = 0u;
    uint v7588 = 0u;
    uint v7589 = 0u;
    uint v7590 = 0u;
    uint v7591 = 0u;
    uint v7592 = 0u;
    uint v7593 = 0u;
    uint v7594 = 0u;
    uint v7595 = 0u;
    uint v7596 = 0u;
    uint v7597 = 0u;
    uint v7598 = 0u;
    uint v7599 = 0u;
    uint v7600 = 0u;
    uint v7601 = 0u;
    uint v7602 = 0u;
    uint v7603 = 0u;
    uint v7604 = 0u;
    uint v7605 = 0u;
    uint v7606 = 0u;
    uint v7607 = 0u;
    uint v7608 = 0u;
    uint v7617 = 0u;
    uint v7627 = 0u;
    uint v7630 = 0u;
    uint v7635 = 0u;
    uint v7638 = 0u;
    uint v7640 = 0u;
    uint v7648 = 0u;
    uint v7650 = 0u;
    uint v7651 = 0u;
    uint v7655 = 0u;
    uint v7656 = 0u;
    uint v7659 = 0u;
    uint v7661 = 0u;
    uint v7667 = 0u;
    uint v7668 = 0u;
    uint v7676 = 0u;
    uint v7683 = 0u;
    uint v7686 = 0u;
    uint v7692 = 0u;
    uint v7693 = 0u;
    uint v7701 = 0u;
    uint v7711 = 0u;
    uint v7713 = 0u;
    uint v7714 = 0u;
    uint v7718 = 0u;
    uint v7726 = 0u;
    uint v7732 = 0u;
    uint v7733 = 0u;
    uint v7741 = 0u;
    uint v7748 = 0u;
    uint v7757 = 0u;
    uint v7760 = 0u;
    uint v7767 = 0u;
    uint v7775 = 0u;
    uint v7779 = 0u;
    uint v7782 = 0u;
    uint v7785 = 0u;
    uint v7792 = 0u;
    uint v7800 = 0u;
    uint v7804 = 0u;
    uint v7807 = 0u;
    uint v7814 = 0u;
    uint v7823 = 0u;
    uint v7829 = 0u;
    uint v7830 = 0u;
    uint v7838 = 0u;
    uint v7845 = 0u;
    uint v7848 = 0u;
    uint v7850 = 0u;
    uint v7851 = 0u;
    uint v7852 = 0u;
    uint v7855 = 0u;
    uint v7856 = 0u;
    uint v7857 = 0u;
    uint v7858 = 0u;
    uint v7859 = 0u;
    uint v7860 = 0u;
    uint v7861 = 0u;
    uint v7867 = 0u;
    uint v7869 = 0u;
    uint v7870 = 0u;
    uint v7871 = 0u;
    uint v7872 = 0u;
    uint v7873 = 0u;
    uint v7874 = 0u;
    uint v7875 = 0u;
    uint v7876 = 0u;
    uint v7877 = 0u;
    float v7881 = 0.0f;
    float v7882 = 0.0f;
    uint64_t v7884 = 0ull;
    float v7889 = 0.0f;
    float v7890 = 0.0f;
    uint v7891 = 0u;
    float v7892 = 0.0f;
    float v7893 = 0.0f;
    uint v7894 = 0u;
    float v7898 = 0.0f;
    float v7899 = 0.0f;
    float v7900 = 0.0f;
    float v7901 = 0.0f;
    uint v7913 = 0u;
    uint v7915 = 0u;
    uint v7920 = 0u;
    uint v7926 = 0u;
    uint v7927 = 0u;
    bool v7934 = false;
    uint v7936 = 0u;
    uint v7940 = 0u;
    uint v7941 = 0u;
    bool v7944 = false;
    uint v8099 = 0u;
    uint v8101 = 0u;
    uint v8103 = 0u;
    uint v8105 = 0u;
    uint v8109 = 0u;
    uint v8111 = 0u;
    uint v8113 = 0u;
    uint v8115 = 0u;
    float v8148 = 0.0f;
    float v8150 = 0.0f;
    float v8151 = 0.0f;
    float v8153 = 0.0f;
    float v8154 = 0.0f;
    float v8156 = 0.0f;
    float v8157 = 0.0f;
    float v8159 = 0.0f;
    float v8160 = 0.0f;
    float v8162 = 0.0f;
    float v8163 = 0.0f;
    float v8165 = 0.0f;
    float v8166 = 0.0f;
    float v8168 = 0.0f;
    float v8169 = 0.0f;
    float v8171 = 0.0f;
    float v8172 = 0.0f;
    float v8174 = 0.0f;
    float v8175 = 0.0f;
    float v8177 = 0.0f;
    float v8178 = 0.0f;
    float v8180 = 0.0f;
    float v8181 = 0.0f;
    float v8183 = 0.0f;
    float v8187 = 0.0f;
    float v8188 = 0.0f;
    float v8189 = 0.0f;
    float v8190 = 0.0f;
    float v8193 = 0.0f;
    float v8194 = 0.0f;
    float v8195 = 0.0f;
    float v8196 = 0.0f;
    float v8199 = 0.0f;
    float v8200 = 0.0f;
    float v8201 = 0.0f;
    float v8202 = 0.0f;
    uint v8203 = 0u;
    uint v8211 = 0u;
    uint v8217 = 0u;
    uint v8218 = 0u;
    bool v8225 = false;
    uint v8227 = 0u;
    float v8233 = 0.0f;
    float v8234 = 0.0f;
    float v8235 = 0.0f;
    float v8236 = 0.0f;
    float v8239 = 0.0f;
    float v8240 = 0.0f;
    float v8241 = 0.0f;
    float v8242 = 0.0f;
    float v8245 = 0.0f;
    float v8246 = 0.0f;
    float v8247 = 0.0f;
    float v8248 = 0.0f;
    bool v8250 = false;
    float v8251 = 0.0f;
    float v8252 = 0.0f;
    float v8253 = 0.0f;
    float v8254 = 0.0f;
    float v8255 = 0.0f;
    float v8256 = 0.0f;
    float v8257 = 0.0f;
    float v8258 = 0.0f;
    float v8259 = 0.0f;
    float v8260 = 0.0f;
    float v8261 = 0.0f;
    float v8262 = 0.0f;
    float v8263 = 0.0f;
    float v8264 = 0.0f;
    float v8265 = 0.0f;
    float v8266 = 0.0f;
    float v8267 = 0.0f;
    float v8268 = 0.0f;
    float v8269 = 0.0f;
    float v8270 = 0.0f;
    float v8271 = 0.0f;
    float v8272 = 0.0f;
    float v8273 = 0.0f;
    float v8274 = 0.0f;
    uint v8438 = 0u;
    uint v8443 = 0u;
    uint v8445 = 0u;
    uint v8446 = 0u;
    uint v8448 = 0u;
    uint v8449 = 0u;
    uint v8450 = 0u;
    uint v8451 = 0u;
    uint v8452 = 0u;
    bool v8471 = false;
    uint v8472 = 0u;
    uint v8473 = 0u;
    uint v8474 = 0u;
    uint v8479 = 0u;
    uint v8485 = 0u;
    uint v8486 = 0u;
    uint v8494 = 0u;
    uint v8501 = 0u;
    uint v8503 = 0u;
    uint v8505 = 0u;
    uint v8507 = 0u;
    uint v8508 = 0u;
    uint v8509 = 0u;
    uint v8510 = 0u;
    uint v8511 = 0u;
    uint v8512 = 0u;
    uint v8513 = 0u;
    uint v8515 = 0u;
    uint v8516 = 0u;
    uint v8517 = 0u;
    uint v8518 = 0u;
    uint v8519 = 0u;
    uint v8520 = 0u;
    uint v8521 = 0u;
    uint v8522 = 0u;
    uint v8523 = 0u;
    uint v8524 = 0u;
    uint v8525 = 0u;
    uint v8526 = 0u;
    uint v8528 = 0u;
    uint v8530 = 0u;
    uint v8535 = 0u;
    uint v8539 = 0u;
    uint v8547 = 0u;
    uint v8549 = 0u;
    uint v8551 = 0u;
    uint v8556 = 0u;
    uint v8562 = 0u;
    uint v8563 = 0u;
    uint v8569 = 0u;
    bool v8573 = false;
    bool v8574 = false;
    uint v8584 = 0u;
    uint v8586 = 0u;
    uint v8591 = 0u;
    bool v8593 = false;
    uint v8595 = 0u;
    uint v8596 = 0u;
    uint v8604 = 0u;
    uint v8610 = 0u;
    uint v8611 = 0u;
    uint v8619 = 0u;
    float v8625 = 0.0f;
    float v8626 = 0.0f;
    float v8627 = 0.0f;
    uint v8630 = 0u;
    uint v8634 = 0u;
    uint v8642 = 0u;
    uint v8648 = 0u;
    uint v8649 = 0u;
    uint v8657 = 0u;
    float v8663 = 0.0f;
    uint v8664 = 0u;
    uint v8672 = 0u;
    uint v8678 = 0u;
    uint v8679 = 0u;
    uint v8687 = 0u;
    float v8693 = 0.0f;
    uint v8694 = 0u;
    uint v8702 = 0u;
    uint v8708 = 0u;
    uint v8709 = 0u;
    uint v8717 = 0u;
    float v8723 = 0.0f;
    uint v8724 = 0u;
    uint v8732 = 0u;
    uint v8738 = 0u;
    uint v8739 = 0u;
    uint v8747 = 0u;
    float v8753 = 0.0f;
    uint v8754 = 0u;
    uint v8762 = 0u;
    uint v8768 = 0u;
    uint v8769 = 0u;
    uint v8777 = 0u;
    float v8783 = 0.0f;
    float v8784 = 0.0f;
    uint v8785 = 0u;
    uint v8793 = 0u;
    uint v8799 = 0u;
    uint v8800 = 0u;
    uint v8808 = 0u;
    float v8814 = 0.0f;
    uint v8815 = 0u;
    uint v8823 = 0u;
    uint v8829 = 0u;
    uint v8830 = 0u;
    uint v8838 = 0u;
    float v8844 = 0.0f;
    uint v8845 = 0u;
    uint v8853 = 0u;
    uint v8859 = 0u;
    uint v8860 = 0u;
    uint v8868 = 0u;
    uint v8904 = 0u;
    uint v8906 = 0u;
    uint v8908 = 0u;
    uint v8910 = 0u;
    uint v8912 = 0u;
    uint v8914 = 0u;
    uint v8916 = 0u;
    uint v8917 = 0u;
    uint v8918 = 0u;
    uint v8919 = 0u;
    uint v8920 = 0u;
    uint v8921 = 0u;
    uint v8924 = 0u;
    uint v8927 = 0u;
    uint v8930 = 0u;
    uint v8941 = 0u;
    uint v8944 = 0u;
    uint v8945 = 0u;
    uint v8946 = 0u;
    uint v8947 = 0u;
    uint v8948 = 0u;
    uint v8949 = 0u;
    uint v8950 = 0u;
    uint v8951 = 0u;
    uint v8952 = 0u;
    uint v8953 = 0u;
    uint v8954 = 0u;
    uint v8955 = 0u;
    uint v8956 = 0u;
    uint v8958 = 0u;
    uint v8959 = 0u;
    uint v8960 = 0u;
    uint v8961 = 0u;
    uint v8962 = 0u;
    uint v8963 = 0u;
    uint v8964 = 0u;
    uint v8965 = 0u;
    uint v8966 = 0u;
    uint v8967 = 0u;
    uint v8968 = 0u;
    uint v8969 = 0u;
    uint v8970 = 0u;
    float v8976 = 0.0f;
    uint v8977 = 0u;
    float v8992 = 0.0f;
    uint v8997 = 0u;
    uint v9003 = 0u;
    uint v9034 = 0u;
    uint v9036 = 0u;
    uint v9038 = 0u;
    uint v9041 = 0u;
    uint v9042 = 0u;
    uint v9043 = 0u;
    uint v9044 = 0u;
    uint v9072 = 0u;
    uint v9074 = 0u;
    uint v9076 = 0u;
    uint v9078 = 0u;
    uint v9102 = 0u;
    uint v9108 = 0u;
    uint v9110 = 0u;
    uint v9111 = 0u;
    uint v9113 = 0u;
    uint v9114 = 0u;
    uint v9115 = 0u;
    uint v9116 = 0u;
    uint v9117 = 0u;
    uint v9120 = 0u;
    uint v9122 = 0u;
    uint v9124 = 0u;
    uint v9125 = 0u;
    uint v9126 = 0u;
    uint v9127 = 0u;
    uint v9128 = 0u;
    uint v9129 = 0u;
    uint v9130 = 0u;
    uint v9132 = 0u;
    uint v9133 = 0u;
    uint v9134 = 0u;
    uint v9135 = 0u;
    uint v9136 = 0u;
    uint v9137 = 0u;
    uint v9138 = 0u;
    uint v9139 = 0u;
    uint v9140 = 0u;
    uint v9141 = 0u;
    uint v9142 = 0u;
    uint v9143 = 0u;
    uint v9144 = 0u;
    uint v9145 = 0u;
    uint v9146 = 0u;
    uint v9147 = 0u;
    uint v9148 = 0u;
    uint v9149 = 0u;
    uint v9150 = 0u;
    uint v9151 = 0u;
    uint v9152 = 0u;
    uint v9153 = 0u;
    uint v9154 = 0u;
    uint v9155 = 0u;
    uint v9156 = 0u;
    uint v9157 = 0u;
    uint v9158 = 0u;
    uint v9161 = 0u;
    bool v9164 = false;
    bool v9165 = false;
    float v9179 = 0.0f;
    float v9180 = 0.0f;
    float v9182 = 0.0f;
    uint v9191 = 0u;
    uint v9201 = 0u;
    uint v9204 = 0u;
    uint v9205 = 0u;
    uint v9211 = 0u;
    uint v9216 = 0u;
    uint v9219 = 0u;
    uint v9220 = 0u;
    uint v9221 = 0u;
    uint v9222 = 0u;
    uint v9223 = 0u;
    uint v9224 = 0u;
    uint v9225 = 0u;
    uint v9226 = 0u;
    uint v9229 = 0u;
    uint v9230 = 0u;
    uint v9231 = 0u;
    uint v9232 = 0u;
    uint v9233 = 0u;
    uint v9234 = 0u;
    uint v9235 = 0u;
    uint v9236 = 0u;
    uint v9237 = 0u;
    uint v9243 = 0u;
    uint v9250 = 0u;
    uint v9254 = 0u;
    uint v9255 = 0u;
    uint v9262 = 0u;
    uint v9269 = 0u;
    uint v9277 = 0u;
    uint v9281 = 0u;
    uint v9284 = 0u;
    uint v9298 = 0u;
    uint v9299 = 0u;
    uint v9303 = 0u;
    uint v9304 = 0u;
    uint v9305 = 0u;
    uint v9306 = 0u;
    uint v9307 = 0u;
    uint v9308 = 0u;
    uint v9309 = 0u;
    uint v9310 = 0u;
    uint v9311 = 0u;
    uint v9312 = 0u;
    uint v9313 = 0u;
    uint v9314 = 0u;
    uint v9315 = 0u;
    uint v9316 = 0u;
    uint v9317 = 0u;
    uint v9318 = 0u;
    uint v9319 = 0u;
    uint v9320 = 0u;
    uint v9321 = 0u;
    uint v9322 = 0u;
    uint v9323 = 0u;
    uint v9324 = 0u;
    uint v9325 = 0u;
    uint v9326 = 0u;
    uint v9327 = 0u;
    uint v9328 = 0u;
    uint v9329 = 0u;
    uint v9338 = 0u;
    uint v9348 = 0u;
    uint v9351 = 0u;
    uint v9356 = 0u;
    uint v9359 = 0u;
    uint v9361 = 0u;
    uint v9369 = 0u;
    uint v9371 = 0u;
    uint v9372 = 0u;
    uint v9376 = 0u;
    uint v9377 = 0u;
    uint v9380 = 0u;
    uint v9382 = 0u;
    uint v9388 = 0u;
    uint v9389 = 0u;
    uint v9397 = 0u;
    uint v9404 = 0u;
    uint v9407 = 0u;
    uint v9413 = 0u;
    uint v9414 = 0u;
    uint v9422 = 0u;
    uint v9432 = 0u;
    uint v9434 = 0u;
    uint v9435 = 0u;
    uint v9439 = 0u;
    uint v9447 = 0u;
    uint v9453 = 0u;
    uint v9454 = 0u;
    uint v9462 = 0u;
    uint v9469 = 0u;
    uint v9478 = 0u;
    uint v9481 = 0u;
    uint v9488 = 0u;
    uint v9496 = 0u;
    uint v9500 = 0u;
    uint v9503 = 0u;
    uint v9506 = 0u;
    uint v9513 = 0u;
    uint v9521 = 0u;
    uint v9525 = 0u;
    uint v9528 = 0u;
    uint v9535 = 0u;
    uint v9544 = 0u;
    uint v9550 = 0u;
    uint v9551 = 0u;
    uint v9559 = 0u;
    uint v9566 = 0u;
    uint v9569 = 0u;
    uint v9571 = 0u;
    uint v9572 = 0u;
    uint v9573 = 0u;
    uint v9576 = 0u;
    uint v9577 = 0u;
    uint v9578 = 0u;
    uint v9579 = 0u;
    uint v9580 = 0u;
    uint v9581 = 0u;
    uint v9582 = 0u;
    uint v9589 = 0u;
    uint v9590 = 0u;
    uint v9591 = 0u;
    uint v9592 = 0u;
    uint v9593 = 0u;
    uint v9594 = 0u;
    uint v9595 = 0u;
    uint v9596 = 0u;
    uint v9597 = 0u;
    uint v9598 = 0u;
    float v9602 = 0.0f;
    float v9603 = 0.0f;
    uint64_t v9605 = 0ull;
    float v9610 = 0.0f;
    float v9611 = 0.0f;
    uint v9612 = 0u;
    float v9613 = 0.0f;
    float v9614 = 0.0f;
    uint v9615 = 0u;
    float v9619 = 0.0f;
    float v9620 = 0.0f;
    float v9621 = 0.0f;
    float v9622 = 0.0f;
    uint v9634 = 0u;
    uint v9636 = 0u;
    uint v9641 = 0u;
    uint v9647 = 0u;
    uint v9648 = 0u;
    bool v9655 = false;
    uint v9657 = 0u;
    uint v9661 = 0u;
    uint v9662 = 0u;
    bool v9665 = false;
    uint v9820 = 0u;
    uint v9822 = 0u;
    uint v9824 = 0u;
    uint v9826 = 0u;
    uint v9830 = 0u;
    uint v9832 = 0u;
    uint v9834 = 0u;
    uint v9836 = 0u;
    float v9869 = 0.0f;
    float v9871 = 0.0f;
    float v9872 = 0.0f;
    float v9874 = 0.0f;
    float v9875 = 0.0f;
    float v9877 = 0.0f;
    float v9878 = 0.0f;
    float v9880 = 0.0f;
    float v9881 = 0.0f;
    float v9883 = 0.0f;
    float v9884 = 0.0f;
    float v9886 = 0.0f;
    float v9887 = 0.0f;
    float v9889 = 0.0f;
    float v9890 = 0.0f;
    float v9892 = 0.0f;
    float v9893 = 0.0f;
    float v9895 = 0.0f;
    float v9896 = 0.0f;
    float v9898 = 0.0f;
    float v9899 = 0.0f;
    float v9901 = 0.0f;
    float v9902 = 0.0f;
    float v9904 = 0.0f;
    float v9908 = 0.0f;
    float v9909 = 0.0f;
    float v9910 = 0.0f;
    float v9911 = 0.0f;
    float v9914 = 0.0f;
    float v9915 = 0.0f;
    float v9916 = 0.0f;
    float v9917 = 0.0f;
    float v9920 = 0.0f;
    float v9921 = 0.0f;
    float v9922 = 0.0f;
    float v9923 = 0.0f;
    uint v9924 = 0u;
    uint v9932 = 0u;
    uint v9938 = 0u;
    uint v9939 = 0u;
    bool v9946 = false;
    uint v9948 = 0u;
    float v9954 = 0.0f;
    float v9955 = 0.0f;
    float v9956 = 0.0f;
    float v9957 = 0.0f;
    float v9960 = 0.0f;
    float v9961 = 0.0f;
    float v9962 = 0.0f;
    float v9963 = 0.0f;
    float v9966 = 0.0f;
    float v9967 = 0.0f;
    float v9968 = 0.0f;
    float v9969 = 0.0f;
    bool v9971 = false;
    float v9972 = 0.0f;
    float v9973 = 0.0f;
    float v9974 = 0.0f;
    float v9975 = 0.0f;
    float v9976 = 0.0f;
    float v9977 = 0.0f;
    float v9978 = 0.0f;
    float v9979 = 0.0f;
    float v9980 = 0.0f;
    float v9981 = 0.0f;
    float v9982 = 0.0f;
    float v9983 = 0.0f;
    float v9984 = 0.0f;
    float v9985 = 0.0f;
    float v9986 = 0.0f;
    float v9987 = 0.0f;
    float v9988 = 0.0f;
    float v9989 = 0.0f;
    float v9990 = 0.0f;
    float v9991 = 0.0f;
    float v9992 = 0.0f;
    float v9993 = 0.0f;
    float v9994 = 0.0f;
    float v9995 = 0.0f;
    uint v10159 = 0u;
    uint v10164 = 0u;
    uint v10166 = 0u;
    uint v10167 = 0u;
    uint v10169 = 0u;
    uint v10170 = 0u;
    uint v10171 = 0u;
    uint v10172 = 0u;
    uint v10173 = 0u;
    bool v10192 = false;
    uint v10193 = 0u;
    uint v10194 = 0u;
    uint v10195 = 0u;
    uint v10200 = 0u;
    uint v10206 = 0u;
    uint v10207 = 0u;
    uint v10215 = 0u;
    uint v10222 = 0u;
    uint v10224 = 0u;
    uint v10226 = 0u;
    uint v10228 = 0u;
    uint v10229 = 0u;
    uint v10230 = 0u;
    uint v10231 = 0u;
    uint v10232 = 0u;
    uint v10233 = 0u;
    uint v10234 = 0u;
    uint v10236 = 0u;
    uint v10237 = 0u;
    uint v10238 = 0u;
    uint v10239 = 0u;
    uint v10240 = 0u;
    uint v10241 = 0u;
    uint v10242 = 0u;
    uint v10243 = 0u;
    uint v10244 = 0u;
    uint v10245 = 0u;
    uint v10246 = 0u;
    uint v10247 = 0u;
    uint v10249 = 0u;
    uint v10251 = 0u;
    uint v10256 = 0u;
    uint v10260 = 0u;
    uint v10268 = 0u;
    uint v10270 = 0u;
    uint v10272 = 0u;
    uint v10277 = 0u;
    uint v10283 = 0u;
    uint v10284 = 0u;
    uint v10290 = 0u;
    bool v10294 = false;
    bool v10295 = false;
    uint v10305 = 0u;
    uint v10307 = 0u;
    uint v10312 = 0u;
    bool v10314 = false;
    uint v10316 = 0u;
    uint v10317 = 0u;
    uint v10325 = 0u;
    uint v10331 = 0u;
    uint v10332 = 0u;
    uint v10340 = 0u;
    float v10346 = 0.0f;
    float v10347 = 0.0f;
    float v10348 = 0.0f;
    uint v10351 = 0u;
    uint v10355 = 0u;
    uint v10363 = 0u;
    uint v10369 = 0u;
    uint v10370 = 0u;
    uint v10378 = 0u;
    float v10384 = 0.0f;
    uint v10385 = 0u;
    uint v10393 = 0u;
    uint v10399 = 0u;
    uint v10400 = 0u;
    uint v10408 = 0u;
    float v10414 = 0.0f;
    uint v10415 = 0u;
    uint v10423 = 0u;
    uint v10429 = 0u;
    uint v10430 = 0u;
    uint v10438 = 0u;
    float v10444 = 0.0f;
    uint v10445 = 0u;
    uint v10453 = 0u;
    uint v10459 = 0u;
    uint v10460 = 0u;
    uint v10468 = 0u;
    float v10474 = 0.0f;
    uint v10475 = 0u;
    uint v10483 = 0u;
    uint v10489 = 0u;
    uint v10490 = 0u;
    uint v10498 = 0u;
    float v10504 = 0.0f;
    float v10505 = 0.0f;
    uint v10506 = 0u;
    uint v10514 = 0u;
    uint v10520 = 0u;
    uint v10521 = 0u;
    uint v10529 = 0u;
    float v10535 = 0.0f;
    uint v10536 = 0u;
    uint v10544 = 0u;
    uint v10550 = 0u;
    uint v10551 = 0u;
    uint v10559 = 0u;
    float v10565 = 0.0f;
    uint v10566 = 0u;
    uint v10574 = 0u;
    uint v10580 = 0u;
    uint v10581 = 0u;
    uint v10589 = 0u;
    uint v10625 = 0u;
    uint v10627 = 0u;
    uint v10629 = 0u;
    uint v10631 = 0u;
    uint v10633 = 0u;
    uint v10635 = 0u;
    uint v10637 = 0u;
    uint v10638 = 0u;
    uint v10639 = 0u;
    uint v10640 = 0u;
    uint v10641 = 0u;
    uint v10642 = 0u;
    uint v10645 = 0u;
    uint v10649 = 0u;
    uint v10652 = 0u;
    uint v10662 = 0u;
    uint v10665 = 0u;
    uint v10666 = 0u;
    uint v10667 = 0u;
    uint v10668 = 0u;
    uint v10669 = 0u;
    uint v10670 = 0u;
    uint v10671 = 0u;
    uint v10672 = 0u;
    uint v10673 = 0u;
    uint v10674 = 0u;
    uint v10675 = 0u;
    uint v10676 = 0u;
    uint v10677 = 0u;
    uint v10679 = 0u;
    uint v10680 = 0u;
    uint v10681 = 0u;
    uint v10682 = 0u;
    uint v10683 = 0u;
    uint v10684 = 0u;
    uint v10685 = 0u;
    uint v10686 = 0u;
    uint v10687 = 0u;
    uint v10688 = 0u;
    uint v10689 = 0u;
    uint v10690 = 0u;
    uint v10691 = 0u;
    float v10697 = 0.0f;
    uint v10698 = 0u;
    float v10713 = 0.0f;
    uint v10718 = 0u;
    uint v10724 = 0u;
    uint v10755 = 0u;
    uint v10757 = 0u;
    uint v10759 = 0u;
    uint v10762 = 0u;
    uint v10763 = 0u;
    uint v10764 = 0u;
    uint v10765 = 0u;
    uint v10793 = 0u;
    uint v10795 = 0u;
    uint v10797 = 0u;
    uint v10799 = 0u;
    uint v10829 = 0u;
    uint v10831 = 0u;
    uint v10832 = 0u;
    uint v10834 = 0u;
    uint v10835 = 0u;
    uint v10836 = 0u;
    uint v10837 = 0u;
    uint v10840 = 0u;
    uint v10842 = 0u;
    uint v10844 = 0u;
    uint v10845 = 0u;
    uint v10846 = 0u;
    uint v10847 = 0u;
    uint v10848 = 0u;
    uint v10849 = 0u;
    uint v10851 = 0u;
    uint v10852 = 0u;
    uint v10853 = 0u;
    uint v10854 = 0u;
    uint v10855 = 0u;
    uint v10856 = 0u;
    uint v10857 = 0u;
    uint v10858 = 0u;
    uint v10859 = 0u;
    uint v10860 = 0u;
    uint v10861 = 0u;
    uint v10862 = 0u;
    uint v10863 = 0u;
    uint v10864 = 0u;
    uint v10865 = 0u;
    uint v10866 = 0u;
    uint v10867 = 0u;
    uint v10868 = 0u;
    uint v10869 = 0u;
    uint v10870 = 0u;
    uint v10871 = 0u;
    uint v10872 = 0u;
    uint v10873 = 0u;
    uint v10874 = 0u;
    uint v10875 = 0u;
    uint v10876 = 0u;
    uint v10879 = 0u;
    bool v10882 = false;
    bool v10883 = false;
    float v10889 = 0.0f;
    float v10890 = 0.0f;
    float v10893 = 0.0f;
    bool v10894 = false;
    float v10895 = 0.0f;
    bool v10896 = false;
    float v10903 = 0.0f;
    uint v10912 = 0u;
    uint v10916 = 0u;
    uint v10918 = 0u;
    uint v10921 = 0u;
    uint v10922 = 0u;
    float v10926 = 0.0f;
    float v10928 = 0.0f;
    float v10930 = 0.0f;
    float v10932 = 0.0f;
    float v10934 = 0.0f;
    float v10935 = 0.0f;
    float v10936 = 0.0f;
    float v10937 = 0.0f;
    float v10938 = 0.0f;
    float v10939 = 0.0f;
    float v10940 = 0.0f;
    float v10941 = 0.0f;
    uint v10943 = 0u;
    uint v10945 = 0u;
    uint v10947 = 0u;
    uint v10949 = 0u;
    uint v10950 = 0u;
    uint v10951 = 0u;
    uint v10952 = 0u;
    uint v10953 = 0u;
    float v10954 = 0.0f;
    float v10957 = 0.0f;
    float v10960 = 0.0f;
    uint v10963 = 0u;
    uint v10964 = 0u;
    uint v10965 = 0u;
    uint v10973 = 0u;
    uint v10975 = 0u;
    uint v10978 = 0u;
    uint v10992 = 0u;
    uint v10995 = 0u;
    float v10998 = 0.0f;
    float v10999 = 0.0f;
    float v11001 = 0.0f;
    uint v11008 = 0u;
    float v11010 = 0.0f;
    uint v11015 = 0u;
    float v11016 = 0.0f;
    uint v11020 = 0u;
    uint v11022 = 0u;
    uint v11023 = 0u;
    uint v11024 = 0u;
    uint v11025 = 0u;
    uint v11026 = 0u;
    uint v11027 = 0u;
    bool v11029 = false;
    uint v11030 = 0u;
    bool v11031 = false;
    bool v11032 = false;
    uint v11089 = 0u;
    uint v11090 = 0u;
    uint v11091 = 0u;
    uint v11092 = 0u;
    uint v11095 = 0u;
    uint v11096 = 0u;
    uint v11097 = 0u;
    uint v11098 = 0u;
    uint v11099 = 0u;
    bool v11100 = false;
    uint v11157 = 0u;
    uint v11158 = 0u;
    uint v11159 = 0u;
    uint v11160 = 0u;
    uint v11163 = 0u;
    uint v11164 = 0u;
    uint v11165 = 0u;
    uint v11166 = 0u;
    uint v11167 = 0u;
    uint v11168 = 0u;
    bool v11169 = false;
    uint v11226 = 0u;
    uint v11227 = 0u;
    uint v11228 = 0u;
    uint v11229 = 0u;
    uint v11232 = 0u;
    uint v11233 = 0u;
    uint v11234 = 0u;
    uint v11235 = 0u;
    uint v11236 = 0u;
    uint v11293 = 0u;
    uint v11294 = 0u;
    uint v11295 = 0u;
    uint v11296 = 0u;
    uint v11299 = 0u;
    uint v11300 = 0u;
    uint v11301 = 0u;
    uint v11302 = 0u;
    uint v11304 = 0u;
    uint v11306 = 0u;
    uint v11317 = 0u;
    uint v11334 = 0u;
    float v11336 = 0.0f;
    float v11342 = 0.0f;
    float v11344 = 0.0f;
    float v11346 = 0.0f;
    float v11348 = 0.0f;
    float v11350 = 0.0f;
    uint v11352 = 0u;
    uint v11354 = 0u;
    uint v11356 = 0u;
    uint v11358 = 0u;
    uint v11359 = 0u;
    uint v11360 = 0u;
    uint v11361 = 0u;
    uint v11362 = 0u;
    float v11363 = 0.0f;
    float v11366 = 0.0f;
    float v11369 = 0.0f;
    uint v11374 = 0u;
    uint v11382 = 0u;
    uint v11384 = 0u;
    uint v11387 = 0u;
    uint v11394 = 0u;
    uint v11397 = 0u;
    uint v11400 = 0u;
    uint v11408 = 0u;
    float v11409 = 0.0f;
    float v11410 = 0.0f;
    float v11413 = 0.0f;
    float v11419 = 0.0f;
    uint v11424 = 0u;
    uint v11425 = 0u;
    float v11426 = 0.0f;
    uint v11430 = 0u;
    uint v11432 = 0u;
    uint v11433 = 0u;
    bool v11435 = false;
    uint v11436 = 0u;
    bool v11437 = false;
    bool v11438 = false;
    float v11497 = 0.0f;
    uint v11500 = 0u;
    bool v11501 = false;
    float v11560 = 0.0f;
    uint v11563 = 0u;
    uint v11564 = 0u;
    bool v11565 = false;
    float v11624 = 0.0f;
    uint v11627 = 0u;
    float v11686 = 0.0f;
    uint v11690 = 0u;
    uint v11692 = 0u;
    uint v11698 = 0u;
    uint v11716 = 0u;
    uint v11718 = 0u;
    uint v11720 = 0u;
    uint v11721 = 0u;
    uint v11725 = 0u;
    uint v11727 = 0u;
    uint v11745 = 0u;
    uint v11747 = 0u;
    uint v11749 = 0u;
    uint v11750 = 0u;
    uint v11753 = 0u;
    uint v11771 = 0u;
    uint v11773 = 0u;
    uint v11775 = 0u;
    uint v11776 = 0u;
    uint v11781 = 0u;
    uint v11782 = 0u;
    uint v11783 = 0u;
    uint v11784 = 0u;
    uint v11785 = 0u;
    uint v11786 = 0u;
    uint v11787 = 0u;
    uint v11788 = 0u;
    uint v11789 = 0u;
    uint v11790 = 0u;
    uint v11791 = 0u;
    uint v11792 = 0u;
    uint v11793 = 0u;
    uint v11794 = 0u;
    uint v11795 = 0u;
    uint v11796 = 0u;
    uint v11823 = 0u;
    uint v11830 = 0u;
    uint v11860 = 0u;
    bool v11861 = false;
    uint v11866 = 0u;
    uint v11878 = 0u;
    uint v11879 = 0u;
    uint v11888 = 0u;
    bool v11891 = false;
    bool v11895 = false;
    uint v11896 = 0u;
    uint v11907 = 0u;
    uint v11928 = 0u;
    uint v11935 = 0u;
    uint v11937 = 0u;
    uint v11947 = 0u;

    uint _pc = 0u;
    uint v1 = gid.x;
    uint v2 = gidx;
    uint v3 = WaveReadLaneFirst(v2);
    uint v4 = (v3 & 4294967232u);
    uint v5 = WaveGetLaneIndex();
    uint v6 = (v4 + v5);
    v7 = (v6 % 32u);
    uint4 v10 = ud[1u];
    uint v11 = v10.y;
    uint v12 = (v11 + 64u);
    uint v13 = (v12 >> 5u);
    v14 = min(v13, 2097151u);
    float4 v17 = heap_buf(v14).Load(v1);
    float v18 = v17.x;
    uint v19 = asuint(v18);
    uint v21 = v10.x;
    uint4 v22 = ud[2u];
    uint v23 = v22.x;
    uint v24 = v22.y;
    v29 = v22.z;
    uint v30 = v22.w;
    uint4 v31 = ud[3u];
    uint v32 = v31.x;
    uint v33 = v31.y;
    uint v34 = v31.z;
    uint v41 = (v19 >> 27u);
    v42 = (v41 + 4294967295u);
    uint v46 = (v11 >> 5u);
    v47 = min(v46, 2097151u);
    uint v50 = (v19 & 134217727u);
    v51 = (v50 + v7);
    uint v63 = (v21 + 224u);
    uint v64 = (v63 >> 5u);
    v65 = min(v64, 2097151u);
    uint v68 = (v11 + 224u);
    uint v69 = (v68 >> 5u);
    uint v70 = min(v69, 2097151u);
    v74 = (v70 | 2097152u);
    uint v91 = (v11 + 160u);
    uint v92 = (v91 >> 5u);
    uint v93 = min(v92, 2097151u);
    v94 = (v93 | 2097152u);
    float4 v105 = float4(asfloat(heap_bab(v94).Load2(76u)), 0.0f, 0.0f);
    float v106 = v105.x;
    float v108 = v105.y;
    float4 v109 = asfloat(heap_bab(v94).Load4(32u));
    v110 = v109.z;
    v112 = v109.w;
    float4 v113 = float4(asfloat(heap_bab(v94).Load(48u)), 0.0f, 0.0f, 0.0f);
    v114 = v113.x;
    float v115 = (v108 + v108);
    v116 = (v106 + v106);
    v117 = (asfloat(0x80000000u) - v115);
    float4 v122 = asfloat(heap_bab(v94).Load4(16u));
    v123 = v122.x;
    v125 = v122.y;
    v127 = v122.z;
    v129 = v122.w;
    v131 = v109.x;
    v133 = v109.y;
    uint v259 = (v11 + 128u);
    uint v260 = (v259 >> 5u);
    v261 = min(v260, 2097151u);
    uint v267 = (v11 + 448u);
    uint v268 = (v267 >> 5u);
    v269 = min(v268, 2097151u);
    uint4 v272 = heap_cb(v269).d[17u];
    uint v273 = v272.x;
    uint v274 = v272.y;
    uint v275 = v272.z;
    uint v276 = v272.w;
    float v277 = asfloat(v274);
    v278 = asfloat(v273);
    v279 = (v277 - v278);
    v280 = asfloat(v275);
    v281 = asfloat(v276);
    uint v310 = (v11 + 448u);
    uint v311 = (v310 >> 5u);
    v312 = min(v311, 2097151u);
    uint4 v315 = heap_cb(v312).d[6u];
    uint v316 = v315.y;
    float v332 = asfloat(v316);
    v333 = (asfloat(0x80000000u) - v332);
    uint v354 = (v21 + 896u);
    uint v355 = (v354 >> 5u);
    uint v356 = min(v355, 2097151u);
    v357 = (v356 | 2097152u);
    float4 v374 = asfloat(heap_bab(v357).Load4(1200u));
    v375 = v374.x;
    v377 = v374.y;
    v379 = v374.z;
    v381 = v374.w;
    float4 v382 = float4(asfloat(heap_bab(v357).Load(1292u)), 0.0f, 0.0f, 0.0f);
    v383 = v382.x;
    float4 v409 = float4(asfloat(heap_bab(v357).Load2(1836u)), 0.0f, 0.0f);
    float v410 = v409.x;
    uint v411 = asuint(v410);
    v412 = (v411 + 4294967295u);
    uint v432 = (v11 + 448u);
    uint v433 = (v432 >> 5u);
    v434 = min(v433, 2097151u);
    uint4 v437 = heap_cb(v434).d[10u];
    v438 = v437.y;
    float4 v455 = float4(asfloat(heap_bab(v357).Load2(1032u)), 0.0f, 0.0f);
    float v456 = v455.x;
    uint v457 = asuint(v456);
    uint v458 = (v11 + 448u);
    uint v459 = (v458 >> 5u);
    v460 = min(v459, 2097151u);
    uint4 v463 = heap_cb(v460).d[10u];
    uint v464 = v463.x;
    v470 = float(v457);
    float v471 = asfloat(v464);
    v472 = (asfloat(0x405db3d7u) * v471);
    v475 = asuint(v472);
    uint v496 = (v11 + 448u);
    uint v497 = (v496 >> 5u);
    v498 = min(v497, 2097151u);
    uint4 v501 = heap_cb(v498).d[10u];
    v502 = v501.y;
    uint v511 = (v21 + 608u);
    uint v512 = (v511 >> 5u);
    uint v513 = min(v512, 2097151u);
    uint v514 = (v11 + 448u);
    uint v515 = (v514 >> 5u);
    v516 = min(v515, 2097151u);
    uint4 v519 = heap_cb(v516).d[7u];
    v520 = v519.z;
    float4 v521 = float4(asfloat(heap_bab(v357).Load(1992u)), 0.0f, 0.0f, 0.0f);
    v522 = v521.x;
    v697 = (v23 & 4294967040u);
    v698 = (v24 & 255u);
    uint v699 = (v697 | 48u);
    uint v700 = (v699 >> 16u);
    uint v701 = (v698 & 255u);
    uint v702 = (v701 << 16u);
    uint v703 = (v700 | v702);
    v704 = min(v703, 2097151u);
    uint v705 = (v704 << 3u);
    float4 v706 = float4(asfloat(g_srv_t254.Load2(v705)), 0.0f, 0.0f);
    float v707 = v706.x;
    float v708 = v706.y;
    uint v709 = asuint(v707);
    uint v710 = asuint(v708);
    v711 = (v709 & 2147483647u);
    uint v718 = (v29 + v711);
    v719 = min(v718, 2097151u);
    uint v722 = (v699 & 65535u);
    v723 = (v710 + v722);
    uint v741 = (v24 & 65535u);
    uint64_t v743 = uint64_t(v23);
    uint64_t v744 = uint64_t(v741);
    uint64_t v745 = (v744 << 32ull);
    uint64_t v746 = (v743 | v745);
    uint64_t v747 = (v746 >> 8ull);
    v748 = uint(v747);
    uint v931 = (v697 | 52u);
    uint v932 = (v697 | 56u);
    v933 = (v697 | 116u);
    uint v934 = (v931 >> 16u);
    uint v935 = (v934 | v702);
    v936 = min(v935, 2097151u);
    uint v937 = (v936 << 3u);
    float4 v938 = float4(asfloat(g_srv_t254.Load2(v937)), 0.0f, 0.0f);
    float v939 = v938.x;
    float v940 = v938.y;
    uint v941 = asuint(v939);
    uint v942 = asuint(v940);
    v943 = (v941 & 2147483647u);
    uint v950 = (v29 + v943);
    v951 = min(v950, 2097151u);
    uint v954 = (v931 & 65535u);
    v955 = (v942 + v954);
    uint v959 = (v932 >> 16u);
    uint v960 = (v959 | v702);
    v961 = min(v960, 2097151u);
    uint v962 = (v961 << 3u);
    float4 v963 = float4(asfloat(g_srv_t254.Load2(v962)), 0.0f, 0.0f);
    float v964 = v963.x;
    float v965 = v963.y;
    uint v966 = asuint(v964);
    uint v967 = asuint(v965);
    v968 = (v966 & 2147483647u);
    uint v975 = (v29 + v968);
    v976 = min(v975, 2097151u);
    uint v979 = (v932 & 65535u);
    v980 = (v967 + v979);
    v2323 = (v513 | 2097152u);
    v2783 = (v697 | 112u);
    v3088 = (v30 & 4294967040u);
    uint v3089 = (v32 & 65535u);
    uint v3090 = (v3088 | 48u);
    uint64_t v3091 = uint64_t(v30);
    uint64_t v3092 = uint64_t(v3089);
    uint64_t v3093 = (v3092 << 32ull);
    uint64_t v3094 = (v3091 | v3093);
    uint64_t v3095 = (v3094 >> 8ull);
    v3096 = uint(v3095);
    uint64_t v3097 = (v3095 >> 32ull);
    v3098 = uint(v3097);
    v3099 = (v32 & 255u);
    uint v3100 = (v3090 >> 16u);
    uint v3101 = (v3099 & 255u);
    uint v3102 = (v3101 << 16u);
    uint v3103 = (v3100 | v3102);
    v3104 = min(v3103, 2097151u);
    uint v3105 = (v3104 << 3u);
    float4 v3106 = float4(asfloat(g_srv_t254.Load2(v3105)), 0.0f, 0.0f);
    float v3107 = v3106.x;
    float v3108 = v3106.y;
    uint v3109 = asuint(v3107);
    uint v3110 = asuint(v3108);
    v3111 = (v3109 & 2147483647u);
    uint v3118 = (v29 + v3111);
    v3119 = min(v3118, 2097151u);
    uint v3122 = (v3090 & 65535u);
    v3123 = (v3110 + v3122);
    uint v3318 = (v3088 | 52u);
    uint v3319 = (v3088 | 56u);
    v3320 = (v3088 | 116u);
    uint v3321 = (v3318 >> 16u);
    uint v3322 = (v3321 | v3102);
    v3323 = min(v3322, 2097151u);
    uint v3324 = (v3323 << 3u);
    float4 v3325 = float4(asfloat(g_srv_t254.Load2(v3324)), 0.0f, 0.0f);
    float v3326 = v3325.x;
    float v3327 = v3325.y;
    uint v3328 = asuint(v3326);
    uint v3329 = asuint(v3327);
    v3330 = (v3328 & 2147483647u);
    uint v3337 = (v29 + v3330);
    v3338 = min(v3337, 2097151u);
    uint v3341 = (v3318 & 65535u);
    v3342 = (v3329 + v3341);
    uint v3346 = (v3319 >> 16u);
    uint v3347 = (v3346 | v3102);
    v3348 = min(v3347, 2097151u);
    uint v3349 = (v3348 << 3u);
    float4 v3350 = float4(asfloat(g_srv_t254.Load2(v3349)), 0.0f, 0.0f);
    float v3351 = v3350.x;
    float v3352 = v3350.y;
    uint v3353 = asuint(v3351);
    uint v3354 = asuint(v3352);
    v3355 = (v3353 & 2147483647u);
    uint v3362 = (v29 + v3355);
    v3363 = min(v3362, 2097151u);
    uint v3366 = (v3319 & 65535u);
    v3367 = (v3354 + v3366);
    v4734 = (v513 | 2097152u);
    v5211 = (v23 & 4294967040u);
    uint v5212 = (v24 & 65535u);
    uint v5213 = (v5211 | 48u);
    uint64_t v5214 = uint64_t(v23);
    uint64_t v5215 = uint64_t(v5212);
    uint64_t v5216 = (v5215 << 32ull);
    uint64_t v5217 = (v5214 | v5216);
    uint64_t v5218 = (v5217 >> 8ull);
    v5219 = uint(v5218);
    uint64_t v5220 = (v5218 >> 32ull);
    v5221 = uint(v5220);
    v5222 = (v24 & 255u);
    uint v5229 = (v5213 >> 16u);
    uint v5230 = (v5222 & 255u);
    uint v5231 = (v5230 << 16u);
    uint v5232 = (v5229 | v5231);
    v5233 = min(v5232, 2097151u);
    uint v5234 = (v5233 << 3u);
    float4 v5235 = float4(asfloat(g_srv_t254.Load2(v5234)), 0.0f, 0.0f);
    float v5236 = v5235.x;
    float v5237 = v5235.y;
    uint v5238 = asuint(v5236);
    uint v5239 = asuint(v5237);
    v5240 = (v5238 & 2147483647u);
    uint v5247 = (v29 + v5240);
    v5248 = min(v5247, 2097151u);
    uint v5251 = (v5213 & 65535u);
    v5252 = (v5239 + v5251);
    uint v5439 = (v5211 | 52u);
    uint v5440 = (v5211 | 56u);
    v5441 = (v5211 | 116u);
    uint v5442 = (v5439 >> 16u);
    uint v5443 = (v5442 | v5231);
    v5444 = min(v5443, 2097151u);
    uint v5445 = (v5444 << 3u);
    float4 v5446 = float4(asfloat(g_srv_t254.Load2(v5445)), 0.0f, 0.0f);
    float v5447 = v5446.x;
    float v5448 = v5446.y;
    uint v5449 = asuint(v5447);
    uint v5450 = asuint(v5448);
    v5451 = (v5449 & 2147483647u);
    uint v5458 = (v29 + v5451);
    v5459 = min(v5458, 2097151u);
    uint v5462 = (v5439 & 65535u);
    v5463 = (v5450 + v5462);
    uint v5467 = (v5440 >> 16u);
    uint v5468 = (v5467 | v5231);
    v5469 = min(v5468, 2097151u);
    uint v5470 = (v5469 << 3u);
    float4 v5471 = float4(asfloat(g_srv_t254.Load2(v5470)), 0.0f, 0.0f);
    float v5472 = v5471.x;
    float v5473 = v5471.y;
    uint v5474 = asuint(v5472);
    uint v5475 = asuint(v5473);
    v5476 = (v5474 & 2147483647u);
    uint v5483 = (v29 + v5476);
    v5484 = min(v5483, 2097151u);
    uint v5487 = (v5440 & 65535u);
    v5488 = (v5475 + v5487);
    v6851 = (v513 | 2097152u);
    uint4 v7528 = heap_cb(v516).d[4u];
    v7529 = v7528.w;
    v7532 = (v33 & 4294967040u);
    v7533 = (v34 & 255u);
    uint v7534 = (v7532 | 48u);
    uint v7535 = (v34 & 65535u);
    uint v7536 = (v7534 >> 16u);
    uint v7537 = (v7533 & 255u);
    uint v7538 = (v7537 << 16u);
    uint v7539 = (v7536 | v7538);
    v7540 = min(v7539, 2097151u);
    uint v7541 = (v7540 << 3u);
    float4 v7542 = float4(asfloat(g_srv_t254.Load2(v7541)), 0.0f, 0.0f);
    float v7543 = v7542.x;
    float v7544 = v7542.y;
    uint v7545 = asuint(v7543);
    uint v7546 = asuint(v7544);
    v7547 = (v7545 & 2147483647u);
    uint v7554 = (v29 + v7547);
    v7555 = min(v7554, 2097151u);
    uint v7558 = (v7534 & 65535u);
    v7559 = (v7546 + v7558);
    uint64_t v7571 = uint64_t(v33);
    uint64_t v7572 = uint64_t(v7535);
    uint64_t v7573 = (v7572 << 32ull);
    uint64_t v7574 = (v7571 | v7573);
    uint64_t v7575 = (v7574 >> 8ull);
    v7576 = uint(v7575);
    uint v7755 = (v7532 | 52u);
    uint v7756 = (v7532 | 56u);
    v7757 = (v7532 | 116u);
    uint v7758 = (v7755 >> 16u);
    uint v7759 = (v7758 | v7538);
    v7760 = min(v7759, 2097151u);
    uint v7761 = (v7760 << 3u);
    float4 v7762 = float4(asfloat(g_srv_t254.Load2(v7761)), 0.0f, 0.0f);
    float v7763 = v7762.x;
    float v7764 = v7762.y;
    uint v7765 = asuint(v7763);
    uint v7766 = asuint(v7764);
    v7767 = (v7765 & 2147483647u);
    uint v7774 = (v29 + v7767);
    v7775 = min(v7774, 2097151u);
    uint v7778 = (v7755 & 65535u);
    v7779 = (v7766 + v7778);
    uint v7783 = (v7756 >> 16u);
    uint v7784 = (v7783 | v7538);
    v7785 = min(v7784, 2097151u);
    uint v7786 = (v7785 << 3u);
    float4 v7787 = float4(asfloat(g_srv_t254.Load2(v7786)), 0.0f, 0.0f);
    float v7788 = v7787.x;
    float v7789 = v7787.y;
    uint v7790 = asuint(v7788);
    uint v7791 = asuint(v7789);
    v7792 = (v7790 & 2147483647u);
    uint v7799 = (v29 + v7792);
    v7800 = min(v7799, 2097151u);
    uint v7803 = (v7756 & 65535u);
    v7804 = (v7791 + v7803);
    uint4 v9171 = heap_cb(v516).d[28u];
    uint v9172 = v9171.w;
    uint4 v9173 = heap_cb(v516).d[30u];
    uint v9174 = v9173.w;
    float v9178 = asfloat(v9172);
    v9179 = (asfloat(0x3a83126fu) - v9178);
    v9180 = (asfloat(0x3a83126fu) + v9178);
    float v9181 = asfloat(v9174);
    v9182 = (asfloat(0x3a83126fu) - v9181);
    v9243 = (v513 | 2097152u);
    v9254 = (v33 & 4294967040u);
    v9255 = (v34 & 255u);
    uint v9256 = (v9254 | 48u);
    uint v9257 = (v34 & 65535u);
    uint v9258 = (v9256 >> 16u);
    uint v9259 = (v9255 & 255u);
    uint v9260 = (v9259 << 16u);
    uint v9261 = (v9258 | v9260);
    v9262 = min(v9261, 2097151u);
    uint v9263 = (v9262 << 3u);
    float4 v9264 = float4(asfloat(g_srv_t254.Load2(v9263)), 0.0f, 0.0f);
    float v9265 = v9264.x;
    float v9266 = v9264.y;
    uint v9267 = asuint(v9265);
    uint v9268 = asuint(v9266);
    v9269 = (v9267 & 2147483647u);
    uint v9276 = (v29 + v9269);
    v9277 = min(v9276, 2097151u);
    uint v9280 = (v9256 & 65535u);
    v9281 = (v9268 + v9280);
    uint64_t v9293 = uint64_t(v33);
    uint64_t v9294 = uint64_t(v9257);
    uint64_t v9295 = (v9294 << 32ull);
    uint64_t v9296 = (v9293 | v9295);
    uint64_t v9297 = (v9296 >> 8ull);
    v9298 = uint(v9297);
    uint v9476 = (v9254 | 52u);
    uint v9477 = (v9254 | 56u);
    v9478 = (v9254 | 116u);
    uint v9479 = (v9476 >> 16u);
    uint v9480 = (v9479 | v9260);
    v9481 = min(v9480, 2097151u);
    uint v9482 = (v9481 << 3u);
    float4 v9483 = float4(asfloat(g_srv_t254.Load2(v9482)), 0.0f, 0.0f);
    float v9484 = v9483.x;
    float v9485 = v9483.y;
    uint v9486 = asuint(v9484);
    uint v9487 = asuint(v9485);
    v9488 = (v9486 & 2147483647u);
    uint v9495 = (v29 + v9488);
    v9496 = min(v9495, 2097151u);
    uint v9499 = (v9476 & 65535u);
    v9500 = (v9487 + v9499);
    uint v9504 = (v9477 >> 16u);
    uint v9505 = (v9504 | v9260);
    v9506 = min(v9505, 2097151u);
    uint v9507 = (v9506 << 3u);
    float4 v9508 = float4(asfloat(g_srv_t254.Load2(v9507)), 0.0f, 0.0f);
    float v9509 = v9508.x;
    float v9510 = v9508.y;
    uint v9511 = asuint(v9509);
    uint v9512 = asuint(v9510);
    v9513 = (v9511 & 2147483647u);
    uint v9520 = (v29 + v9513);
    v9521 = min(v9520, 2097151u);
    uint v9524 = (v9477 & 65535u);
    v9525 = (v9512 + v9524);
    uint4 v10887 = heap_cb(v516).d[28u];
    uint v10888 = v10887.w;
    v10889 = asfloat(v10888);
    uint4 v10901 = heap_cb(v516).d[30u];
    uint v10902 = v10901.w;
    v10903 = asfloat(v10902);
    float4 v10925 = asfloat(heap_bab(v357).Load4(1588u));
    v10926 = v10925.x;
    v10928 = v10925.y;
    v10930 = v10925.z;
    v10932 = v10925.w;
    float4 v10933 = float4(asfloat(heap_bab(v357).Load(1680u)), 0.0f, 0.0f, 0.0f);
    v10934 = v10933.x;
    float v10971 = v409.y;
    uint v10972 = asuint(v10971);
    v10973 = (v10972 + 4294967295u);
    float4 v10990 = float4(asfloat(heap_bab(v357).Load2(1420u)), 0.0f, 0.0f);
    float v10991 = v10990.x;
    v10992 = asuint(v10991);
    float v10994 = v10990.y;
    v10995 = asuint(v10994);
    v10998 = float(v10995);
    v10999 = float(v10992);
    uint v11315 = (v11 + 288u);
    uint v11316 = (v11315 >> 5u);
    v11317 = min(v11316, 2097151u);
    uint4 v11331 = heap_cb(v516).d[10u];
    uint v11332 = v11331.x;
    v11336 = asfloat(v11332);
    v11342 = v374.x;
    v11344 = v374.y;
    v11346 = v374.z;
    v11348 = v374.w;
    v11350 = v382.x;
    float v11380 = v409.x;
    uint v11381 = asuint(v11380);
    v11382 = (v11381 + 4294967295u);
    float v11393 = v455.x;
    v11394 = asuint(v11393);
    float v11396 = v455.y;
    v11397 = asuint(v11396);
    uint v11398 = (v21 + 3776u);
    uint v11399 = (v11398 >> 5u);
    v11400 = min(v11399, 2097151u);
    uint v11403 = v519.y;
    v11409 = float(v11397);
    v11410 = float(v11394);
    v11497 = asfloat(v11403);
    v11560 = asfloat(v11403);
    v11624 = asfloat(v11403);
    v11686 = asfloat(v11403);
    uint v11821 = (v11 + 352u);
    uint v11822 = (v11821 >> 5u);
    v11823 = min(v11822, 2097151u);
    uint v11828 = (v11 + 384u);
    uint v11829 = (v11828 >> 5u);
    v11830 = min(v11829, 2097151u);
    uint v11864 = (v11 + 320u);
    uint v11865 = (v11864 >> 5u);
    v11866 = min(v11865, 2097151u);
    uint v11874 = (v11 + 256u);
    uint v11875 = (v11874 >> 5u);
    uint v11876 = min(v11875, 2097151u);
    v11928 = (v11876 | 2097152u);
    _pc = 39u;
    if (_pc == 39u) {
        bool v43 = (v42 >= v7);
        if (v43) {
            _pc = 45u;
        } else {
            v58 = 4294967295u;
            v59 = 4294967295u;
            _pc = 57u;
        }
    }
    if (_pc == 45u) {
        float4 v52 = heap_buf(v47).Load(v51);
        float v53 = v52.x;
        uint v54 = asuint(v53);
        v55 = (65535u & v54);
        v56 = (v54 >> 16u);
        v58 = v56;
        v59 = v55;
        _pc = 57u;
    }
    if (_pc == 57u) {
        bool v60 = (4294967295u != v59);
        if (v60) {
            _pc = 62u;
        } else {
            v11860 = 65535u;
            _pc = 11859u;
        }
    }
    if (_pc == 62u) {
        uint v71 = (v59 << 7u);
        v72 = (v71 + v58);
        uint v73 = (v59 * 12u);
        float4 v77 = float4(asfloat(heap_bab(v74).Load3(v73)), 0.0f);
        float v78 = v77.x;
        v79 = asuint(v78);
        v80 = v77.y;
        v81 = asuint(v80);
        float v82 = v77.z;
        v83 = asuint(v82);
        float4 v84 = heap_buf(v65).Load(v72);
        float v85 = v84.x;
        v86 = asuint(v85);
        bool v87 = (!(0.0f <= v80));
        bool v88 = (1073741823u < v86);
        bool v89 = (v87 || v88);
        if (v89) {
            v11781 = v81;
            v11782 = 31u;
            v11783 = 65535u;
            v11784 = 0u;
            v11785 = 4294967295u;
            v11786 = 4294967295u;
            v11787 = 0u;
            v11788 = 0u;
            v11789 = 4294967295u;
            v11790 = 3212836864u;
            v11791 = 0u;
            v11792 = 0u;
            v11793 = 0u;
            v11794 = 0u;
            v11795 = 0u;
            v11796 = 0u;
            _pc = 11780u;
        } else {
            _pc = 90u;
        }
    }
    if (_pc == 90u) {
        uint v97 = (v79 >> 13u);
        uint v98 = (v97 & 8191u);
        uint v99 = (8191u & v79);
        v100 = (v79 >> 26u);
        float v101 = float(v98);
        float v102 = float(v99);
        float v103 = (0.5f + v101);
        float v104 = (0.5f + v102);
        float v118 = mad(v117, v103, 1.0f);
        float v119 = mad(v116, v104, -1.0f);
        float v120 = mad(v118, v112, v114);
        float v121 = mad(v110, v119, v120);
        v134 = (v121 * v80);
        float v139 = mad(v118, v125, v127);
        float v140 = mad(v118, v131, v133);
        float v141 = mad(v123, v119, v139);
        float v142 = mad(v129, v119, v140);
        uint v143 = (v86 >> 13u);
        uint v144 = (v143 & 8191u);
        uint v145 = (8191u & v86);
        v146 = (v141 * v80);
        v150 = (v142 * v80);
        float v154 = float(v144);
        float v155 = float(v145);
        float v156 = mad(asfloat(0x39800400u), v154, -1.0f);
        uint v157 = asuint(v156);
        float v158 = mad(asfloat(0x39800400u), v155, -1.0f);
        uint v159 = asuint(v158);
        v160 = (2147483647u & v157);
        float v161 = abs(v158);
        float v162 = (1.0f - v161);
        uint v163 = (2147483647u & v159);
        float v164 = abs(v156);
        float v165 = (v162 - v164);
        float v166 = abs(v165);
        float v167 = (1.0f - v166);
        bool v168 = (0.0f < v167);
        bool v169 = (0.0f > v167);
        bool v170 = (v168 || v169);
        float v171 = (1.0f / v167);
        uint v172 = asuint(v171);
        uint v173 = (v170 ? v172 : 0u);
        float v174 = asfloat(v160);
        float v175 = asfloat(v163);
        float v176 = (v174 - v175);
        uint v177 = asuint(v176);
        uint v178 = (v170 ? v177 : 65535u);
        float v179 = asfloat(v178);
        float v180 = asfloat(v173);
        float v181 = mad(v179, v180, 1.0f);
        uint v182 = asuint(v181);
        uint v183 = (v170 ? v182 : 65535u);
        float v184 = asfloat(v183);
        float v185 = (asfloat(0x3f490fdbu) * v184);
        uint v188 = asuint(v185);
        uint v189 = (v170 ? v188 : 0u);
        float v190 = asfloat(v189);
        float v191 = (asfloat(0x3e22f983u) * v190);
        float v194 = (asfloat(0x80000000u) - v167);
        float v195 = mad(v194, v167, asfloat(0x40000000u));
        bool v196 = (0.0f > v158);
        uint v197 = (117440512u & v83);
        float v198 = trunc(v191);
        float v199 = sqrt(v195);
        float v200 = (asfloat(0x80000000u) - v198);
        float v201 = mad(v190, asfloat(0x3e22f983u), v200);
        float v202 = round(v201);
        float v203 = (v201 - v202);
        bool v204 = (v201 == 0.0f);
        float v205 = (v204 ? v201 : v203);
        float v206 = (v205 * asfloat(0x40c90fdbu));
        float v207 = cos(v206);
        float v208 = abs(v205);
        bool v209 = (v208 == asfloat(0x3e800000u));
        float v210 = (v209 ? 0.0f : v207);
        uint v211 = asuint(v210);
        float v212 = (v199 * v167);
        v217 = asuint(v212);
        float v218 = mad(v194, v167, 1.0f);
        uint v219 = asuint(v218);
        v220 = (4u & v100);
        float v221 = sin(v206);
        bool v222 = (v208 == 0.5f);
        float v223 = (v222 ? 0.0f : v221);
        uint v224 = asuint(v223);
        v225 = (0u == v220);
        uint v226 = (2147483647u & v211);
        float v227 = asfloat(v226);
        float v228 = abs(v210);
        float v229 = (asfloat(0x80000000u) - v228);
        float v230 = (v196 ? v229 : v227);
        bool v231 = (0.0f > v156);
        uint v232 = (2147483647u & v224);
        v233 = (v230 * v212);
        v238 = asuint(v233);
        float v239 = asfloat(v232);
        float v240 = abs(v223);
        float v241 = (asfloat(0x80000000u) - v240);
        float v242 = (v231 ? v241 : v239);
        bool v243 = (0.0f > v165);
        uint v244 = (2147483647u & v219);
        v245 = (v242 * v212);
        v249 = asuint(v245);
        float v250 = asfloat(v244);
        float v251 = abs(v218);
        float v252 = (asfloat(0x80000000u) - v251);
        v253 = (v243 ? v252 : v250);
        v254 = asuint(v253);
        v255 = (50331648u == v197);
        bool v256 = (v255 != true);
        bool v257 = (v225 ? v256 : true);
        if (v257) {
            v295 = 0u;
            _pc = 294u;
        } else {
            _pc = 258u;
        }
    }
    if (_pc == 258u) {
        float4 v264 = heap_buf(v261).Load(v72);
        float v265 = v264.x;
        float v282 = mad(v265, v280, v281);
        float v283 = saturate(v282);
        float v284 = mad(v279, v283, v278);
        float v286 = min(v284, v265);
        v292 = asuint(v286);
        v295 = v292;
        _pc = 294u;
    }
    if (_pc == 294u) {
        bool v296 = (119u < v58);
        uint v297 = (1u & v100);
        bool v298 = (1u == v297);
        bool v299 = (v225 && v255);
        uint v300 = (v299 ? 1034147594u : 1017370378u);
        bool v301 = (v296 && v298);
        uint v302 = (v301 ? v300 : v295);
        v303 = asfloat(v302);
        bool v304 = (0.0f == v303);
        if (v304) {
            _pc = 306u;
        } else {
            v351 = 0u;
            v352 = 0u;
            v353 = 0u;
            _pc = 350u;
        }
    }
    if (_pc == 306u) {
        float v307 = (v150 * v150);
        float v317 = mad(v146, v146, v307);
        float v318 = mad(v134, v134, v317);
        float v319 = rsqrt(v318);
        float v320 = (v146 * v319);
        float v325 = (v150 * v319);
        float v328 = (v134 * v319);
        float v334 = (v320 * v333);
        v339 = asuint(v334);
        float v340 = (v325 * v333);
        v344 = asuint(v340);
        float v345 = (v328 * v333);
        v349 = asuint(v345);
        v351 = v339;
        v352 = v344;
        v353 = v349;
        _pc = 350u;
    }
    if (_pc == 350u) {
        float v360 = mad(v303, v233, v146);
        float v361 = mad(v303, v245, v150);
        float v362 = mad(v303, v253, v134);
        v363 = asuint(v362);
        v364 = (8u & v100);
        float v365 = asfloat(v351);
        v366 = (v360 + v365);
        v367 = asuint(v366);
        float v368 = asfloat(v352);
        v369 = (v361 + v368);
        v370 = asuint(v369);
        float v371 = asfloat(v353);
        v372 = (v362 + v371);
        v373 = asuint(v372);
        float v384 = mad(v381, v366, v375);
        v385 = asuint(v384);
        float v386 = mad(v383, v372, v379);
        v387 = asuint(v386);
        float v388 = mad(v381, v369, v377);
        v389 = asuint(v388);
        v391 = 0u;
        v392 = 0u;
        v393 = v385;
        v394 = v389;
        v395 = v387;
        _pc = 390u;
    }
    if (_pc == 390u) {
        while (true) {
            v396 = asfloat(v393);
            float v397 = abs(v396);
            bool v398 = (v397 > 1.0f);
            v399 = asfloat(v394);
            float v400 = abs(v399);
            bool v401 = (v400 > 1.0f);
            v402 = asfloat(v395);
            float v403 = abs(v402);
            bool v404 = (v403 > 1.0f);
            bool v405 = (v404 != true);
            bool v406 = (v401 ? false : v405);
            bool v407 = (v398 ? false : v406);
            if (v407) {
                v417 = 0u;
                _pc = 416u;
            } else {
                _pc = 408u;
            }
            if (_pc == 408u) {
                bool v413 = (v412 > v392);
                v414 = (v413 ? 4294967295u : 0u);
                v417 = v414;
                _pc = 416u;
            }
            if (_pc == 416u) {
                bool v418 = (4294967295u == v417);
                if (v418) {
                    _pc = 11752u;
                } else {
                    _pc = 419u; break;
                }
            }
            if (_pc == 11752u) {
                v11753 = (v392 + 1u);
                uint v11754 = (v11753 << 4u);
                uint v11756 = (v11754 + 1292u);
                float4 v11757 = asfloat(heap_bab(v357).Load4((v11754 + 1200u)));
                float v11758 = v11757.x;
                float v11761 = v11757.y;
                float v11764 = v11757.z;
                float v11767 = v11757.w;
                float4 v11768 = float4(asfloat(heap_bab(v357).Load(v11756)), 0.0f, 0.0f, 0.0f);
                float v11769 = v11768.x;
                float v11770 = mad(v11767, v366, v11758);
                v11771 = asuint(v11770);
                float v11772 = mad(v11767, v369, v11761);
                v11773 = asuint(v11772);
                float v11774 = mad(v11769, v372, v11764);
                v11775 = asuint(v11774);
                v11776 = (v391 + 1u);
                bool v11777 = (v11776 < 4096u);
                if (v11777) {
                    v391 = v11776;
                    v392 = v11753;
                    v393 = v11771;
                    v394 = v11773;
                    v395 = v11775;
                    _pc = 390u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
    if (_pc == 419u) {
        v420 = mad(v399, 0.5f, 0.5f);
        v421 = asuint(v420);
        v422 = mad(v396, 0.5f, 0.5f);
        v423 = asuint(v422);
        v424 = mad(v402, 0.5f, 0.5f);
        v425 = (1.0f < v420);
        v426 = (1.0f < v422);
        v427 = (1.0f < v424);
        bool v428 = (v427 != true);
        bool v429 = (v426 ? false : v428);
        bool v430 = (v425 ? false : v429);
        if (v430) {
            _pc = 439u;
        } else {
            v441 = v438;
            _pc = 440u;
        }
    }
    if (_pc == 439u) {
        v441 = v364;
        _pc = 440u;
    }
    if (_pc == 440u) {
        bool v442 = (v426 || v427);
        bool v443 = (v425 || v442);
        if (v443) {
            v506 = v441;
            v507 = v423;
            _pc = 505u;
        } else {
            _pc = 444u;
        }
    }
    if (_pc == 444u) {
        v445 = (0.0f <= v422);
        v446 = (0.0f <= v420);
        v447 = (0.0f <= v424);
        v448 = (0u != v441);
        bool v449 = (v448 != true);
        bool v450 = (v447 ? v449 : true);
        bool v451 = (v446 ? v450 : true);
        bool v452 = (v445 ? v451 : true);
        if (v452) {
            v490 = v441;
            v491 = v423;
            _pc = 489u;
        } else {
            _pc = 453u;
        }
    }
    if (_pc == 453u) {
        float v454 = float(v392);
        uint v465 = uint(int(v454));
        uint v466 = (v465 << 4u);
        uint v467 = (1052u + v466);
        float4 v468 = float4(asfloat(heap_bab(v357).Load(v467)), 0.0f, 0.0f, 0.0f);
        float v469 = v468.x;
        float v476 = (1.0f / v470);
        float v477 = (v472 * v469);
        float v482 = (v477 * v476);
        v487 = asuint(v482);
        v490 = v487;
        v491 = v475;
        _pc = 489u;
    }
    if (_pc == 489u) {
        bool v492 = (v447 && v448);
        bool v493 = (v446 && v492);
        bool v494 = (v445 && v493);
        if (v494) {
            _pc = 503u;
        } else {
            v506 = v502;
            v507 = v491;
            _pc = 505u;
        }
    }
    if (_pc == 503u) {
        v506 = v490;
        v507 = v491;
        _pc = 505u;
    }
    if (_pc == 505u) {
        float v508 = (v366 * v366);
        float v523 = mad(v369, v369, v508);
        float v524 = asfloat(v506);
        bool v525 = (0.0f <= v524);
        uint v526 = (v367 >> 23u);
        uint v527 = (v526 & 255u);
        uint v528 = (v367 & 8388607u);
        uint v529 = (v367 >> 31u);
        bool v530 = (v527 == 0u);
        bool v531 = (v527 == 255u);
        bool v532 = (v528 == 0u);
        uint v533 = (v367 & 4194304u);
        bool v534 = (v533 != 0u);
        uint v535 = (v532 ? 6u : 7u);
        uint v536 = (v530 ? v535 : 8u);
        uint v537 = (v531 ? 9u : v536);
        uint v538 = (11u - v537);
        bool v539 = (v529 != 0u);
        uint v540 = (v539 ? v538 : v537);
        uint v541 = (v534 ? 1u : 0u);
        bool v542 = (v532 != true);
        bool v543 = (v542 && v531);
        v544 = (v543 ? v541 : v540);
        uint v545 = (3u >> v544);
        uint v546 = (v545 & 1u);
        v547 = (v546 != 0u);
        uint v548 = (v370 >> 23u);
        uint v549 = (v548 & 255u);
        uint v550 = (v370 & 8388607u);
        uint v551 = (v370 >> 31u);
        bool v552 = (v549 == 0u);
        bool v553 = (v549 == 255u);
        bool v554 = (v550 == 0u);
        uint v555 = (v370 & 4194304u);
        bool v556 = (v555 != 0u);
        uint v557 = (v554 ? 6u : 7u);
        uint v558 = (v552 ? v557 : 8u);
        uint v559 = (v553 ? 9u : v558);
        uint v560 = (11u - v559);
        bool v561 = (v551 != 0u);
        uint v562 = (v561 ? v560 : v559);
        uint v563 = (v556 ? 1u : 0u);
        bool v564 = (v554 != true);
        bool v565 = (v564 && v553);
        v566 = (v565 ? v563 : v562);
        uint v567 = (3u >> v566);
        uint v568 = (v567 & 1u);
        v569 = (v568 != 0u);
        uint v570 = (v373 >> 23u);
        uint v571 = (v570 & 255u);
        uint v572 = (v373 & 8388607u);
        uint v573 = (v373 >> 31u);
        bool v574 = (v571 == 0u);
        bool v575 = (v571 == 255u);
        bool v576 = (v572 == 0u);
        uint v577 = (v373 & 4194304u);
        bool v578 = (v577 != 0u);
        uint v579 = (v576 ? 6u : 7u);
        uint v580 = (v574 ? v579 : 8u);
        uint v581 = (v575 ? 9u : v580);
        uint v582 = (11u - v581);
        bool v583 = (v573 != 0u);
        uint v584 = (v583 ? v582 : v581);
        uint v585 = (v578 ? 1u : 0u);
        bool v586 = (v576 != true);
        bool v587 = (v586 && v575);
        v588 = (v587 ? v585 : v584);
        uint v589 = (3u >> v588);
        uint v590 = (v589 & 1u);
        v591 = (v590 != 0u);
        float v592 = mad(v372, v372, v523);
        v593 = asuint(v592);
        v594 = (v525 ? v506 : 1176256512u);
        float v595 = sqrt(v592);
        v596 = asuint(v595);
        float v597 = abs(v522);
        v598 = (v595 > v597);
        if (v598) {
            _pc = 600u;
        } else {
            v2955 = v506;
            v2956 = v596;
            v2957 = v507;
            v2958 = v593;
            v2959 = v395;
            v2960 = v421;
            v2961 = v217;
            v2962 = v160;
            v2963 = v363;
            v2964 = 0u;
            v2965 = 0u;
            v2966 = v594;
            v2967 = 0u;
            v2968 = 0u;
            v2969 = 0u;
            v2970 = 0u;
            v2971 = 0u;
            v2972 = 0u;
            v2973 = 0u;
            v2974 = 0u;
            v2975 = 0u;
            v2976 = 0u;
            _pc = 2954u;
        }
    }
    if (_pc == 600u) {
        bool v601 = (v569 || v591);
        bool v602 = (v547 || v601);
        if (v602) {
            v2934 = 31u;
            v2935 = 4294967295u;
            v2936 = 4294967295u;
            v2937 = 0u;
            v2938 = 0u;
            v2939 = 4294967295u;
            v2940 = 3212836864u;
            v2941 = 0u;
            v2942 = 0u;
            v2943 = v594;
            v2944 = 0u;
            v2945 = 4294967295u;
            v2946 = 0u;
            v2947 = 0u;
            v2948 = 0u;
            v2949 = 0u;
            v2950 = 0u;
            v2951 = 0u;
            v2952 = 0u;
            v2953 = 0u;
            _pc = 2933u;
        } else {
            _pc = 603u;
        }
    }
    if (_pc == 603u) {
        uint v604 = (516u >> v566);
        uint v605 = (v604 & 1u);
        bool v606 = (v605 != 0u);
        uint v607 = (516u >> v544);
        uint v608 = (v607 & 1u);
        bool v609 = (v608 != 0u);
        uint v610 = (516u >> v588);
        uint v611 = (v610 & 1u);
        bool v612 = (v611 != 0u);
        bool v613 = (v609 || v612);
        bool v614 = (v606 || v613);
        if (v614) {
            v2934 = 31u;
            v2935 = 4294967295u;
            v2936 = 4294967295u;
            v2937 = 0u;
            v2938 = 0u;
            v2939 = 4294967295u;
            v2940 = 3212836864u;
            v2941 = 0u;
            v2942 = 0u;
            v2943 = v594;
            v2944 = 0u;
            v2945 = 4294967295u;
            v2946 = 0u;
            v2947 = 0u;
            v2948 = 0u;
            v2949 = 0u;
            v2950 = 0u;
            v2951 = 0u;
            v2952 = 0u;
            v2953 = 0u;
            _pc = 2933u;
        } else {
            _pc = 615u;
        }
    }
    if (_pc == 615u) {
        uint v616 = (v249 >> 23u);
        uint v617 = (v616 & 255u);
        uint v618 = (v249 & 8388607u);
        uint v619 = (v249 >> 31u);
        bool v620 = (v617 == 0u);
        bool v621 = (v617 == 255u);
        bool v622 = (v618 == 0u);
        uint v623 = (v249 & 4194304u);
        bool v624 = (v623 != 0u);
        uint v625 = (v622 ? 6u : 7u);
        uint v626 = (v620 ? v625 : 8u);
        uint v627 = (v621 ? 9u : v626);
        uint v628 = (11u - v627);
        bool v629 = (v619 != 0u);
        uint v630 = (v629 ? v628 : v627);
        uint v631 = (v624 ? 1u : 0u);
        bool v632 = (v622 != true);
        bool v633 = (v632 && v621);
        v634 = (v633 ? v631 : v630);
        uint v635 = (3u >> v634);
        uint v636 = (v635 & 1u);
        bool v637 = (v636 != 0u);
        uint v638 = (v238 >> 23u);
        uint v639 = (v638 & 255u);
        uint v640 = (v238 & 8388607u);
        uint v641 = (v238 >> 31u);
        bool v642 = (v639 == 0u);
        bool v643 = (v639 == 255u);
        bool v644 = (v640 == 0u);
        uint v645 = (v238 & 4194304u);
        bool v646 = (v645 != 0u);
        uint v647 = (v644 ? 6u : 7u);
        uint v648 = (v642 ? v647 : 8u);
        uint v649 = (v643 ? 9u : v648);
        uint v650 = (11u - v649);
        bool v651 = (v641 != 0u);
        uint v652 = (v651 ? v650 : v649);
        uint v653 = (v646 ? 1u : 0u);
        bool v654 = (v644 != true);
        bool v655 = (v654 && v643);
        v656 = (v655 ? v653 : v652);
        uint v657 = (3u >> v656);
        uint v658 = (v657 & 1u);
        bool v659 = (v658 != 0u);
        uint v660 = (v254 >> 23u);
        uint v661 = (v660 & 255u);
        uint v662 = (v254 & 8388607u);
        uint v663 = (v254 >> 31u);
        bool v664 = (v661 == 0u);
        bool v665 = (v661 == 255u);
        bool v666 = (v662 == 0u);
        uint v667 = (v254 & 4194304u);
        bool v668 = (v667 != 0u);
        uint v669 = (v666 ? 6u : 7u);
        uint v670 = (v664 ? v669 : 8u);
        uint v671 = (v665 ? 9u : v670);
        uint v672 = (11u - v671);
        bool v673 = (v663 != 0u);
        uint v674 = (v673 ? v672 : v671);
        uint v675 = (v668 ? 1u : 0u);
        bool v676 = (v666 != true);
        bool v677 = (v676 && v665);
        v678 = (v677 ? v675 : v674);
        uint v679 = (3u >> v678);
        uint v680 = (v679 & 1u);
        bool v681 = (v680 != 0u);
        bool v682 = (v659 || v681);
        bool v683 = (v637 || v682);
        if (v683) {
            v2934 = 31u;
            v2935 = 4294967295u;
            v2936 = 4294967295u;
            v2937 = 0u;
            v2938 = 0u;
            v2939 = 4294967295u;
            v2940 = 3212836864u;
            v2941 = 0u;
            v2942 = 0u;
            v2943 = v594;
            v2944 = 0u;
            v2945 = 4294967295u;
            v2946 = 0u;
            v2947 = 0u;
            v2948 = 0u;
            v2949 = 0u;
            v2950 = 0u;
            v2951 = 0u;
            v2952 = 0u;
            v2953 = 0u;
            _pc = 2933u;
        } else {
            _pc = 684u;
        }
    }
    if (_pc == 684u) {
        uint v685 = (516u >> v634);
        uint v686 = (v685 & 1u);
        bool v687 = (v686 != 0u);
        uint v688 = (516u >> v656);
        uint v689 = (v688 & 1u);
        bool v690 = (v689 != 0u);
        uint v691 = (516u >> v678);
        uint v692 = (v691 & 1u);
        bool v693 = (v692 != 0u);
        bool v694 = (v690 || v693);
        bool v695 = (v687 || v694);
        if (v695) {
            v2934 = 31u;
            v2935 = 4294967295u;
            v2936 = 4294967295u;
            v2937 = 0u;
            v2938 = 0u;
            v2939 = 4294967295u;
            v2940 = 3212836864u;
            v2941 = 0u;
            v2942 = 0u;
            v2943 = v594;
            v2944 = 0u;
            v2945 = 4294967295u;
            v2946 = 0u;
            v2947 = 0u;
            v2948 = 0u;
            v2949 = 0u;
            v2950 = 0u;
            v2951 = 0u;
            v2952 = 0u;
            v2953 = 0u;
            _pc = 2933u;
        } else {
            _pc = 696u;
        }
    }
    if (_pc == 696u) {
        bool v712 = (v711 == 0u);
        if (v712) {
            _pc = 713u;
        } else {
            _pc = 717u;
        }
    }
    if (_pc == 713u) {
        uint v714 = (v704 % 4095u);
        uint v715 = (v714 + 1u);
        uint v716 = (v715 << 2u);
        g_uav_u253.Store(v716, v704);
        _pc = 717u;
    }
    if (_pc == 717u) {
        float4 v724 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v719)).Load(v723)), 0.0f, 0.0f, 0.0f);
        float v725 = v724.x;
        v726 = asuint(v725);
        uint v727 = WaveGetLaneIndex();
        uint v728 = (v727 & 31u);
        uint v729 = (v728 & 31u);
        uint v730 = (1u << v729);
        uint v731 = (v730 - 1u);
        bool v732 = (v728 >= 32u);
        uint v733 = (v732 ? 4294967295u : v731);
        uint v734 = countbits(v733);
        v735 = mad(asfloat(0x38d1b717u), v253, v372);
        v736 = asuint(v735);
        v737 = mad(asfloat(0x38d1b717u), v233, v366);
        v738 = asuint(v737);
        v739 = mad(asfloat(0x38d1b717u), v245, v369);
        v740 = asuint(v739);
        v742 = (v734 << 2u);
        uint v749 = (v742 >> 2u);
        uint v750 = v749;
        lds[v750] = 4294967295u;
        v752 = 0u;
        v753 = 0u;
        v754 = 0u;
        v755 = 0u;
        v756 = 1176256512u;
        v757 = 0u;
        v758 = v742;
        v759 = 31u;
        v760 = v238;
        v761 = 0u;
        v762 = v594;
        v763 = 0u;
        v764 = 0u;
        v765 = 0u;
        v766 = v249;
        v767 = v738;
        v768 = 0u;
        v769 = v740;
        v770 = v254;
        v771 = 0u;
        v772 = 0u;
        v773 = 4294967295u;
        v774 = 0u;
        v775 = v736;
        v776 = v726;
        v777 = v748;
        v778 = 0u;
        v779 = v726;
        v780 = 0u;
        v781 = 4294967295u;
        v782 = 4294967295u;
        v783 = 4294967295u;
        v784 = 0u;
        _pc = 751u;
    }
    if (_pc == 751u) {
        while (true) {
            bool v785 = (int(1u) > int(v779));
            if (v785) {
                _pc = 787u;
            } else {
                v1031 = v758;
                v1032 = v776;
                v1033 = 3u;
                v1034 = v778;
                v1035 = v779;
                v1036 = v780;
                _pc = 1030u;
            }
            if (_pc == 787u) {
                uint v788 = (2044u & v758);
                uint v789 = (v788 >> 2u);
                uint v790 = v789;
                InterlockedExchange(lds[v790], 4294967295u, v791);
                uint v792 = (v758 >> 7u);
                v793 = (v792 & 4095u);
                bool v794 = (int(0u) < int(v791));
                uint v795 = (v758 >> 20u);
                uint v796 = (v794 ? v795 : v788);
                uint v797 = (4294967168u + v758);
                uint v798 = (v794 ? v797 : v758);
                uint v799 = uint(int(v791) >> int(2u));
                uint v800 = (v799 & 1u);
                uint v801 = (v800 << 31u);
                uint v802 = uint(int(v801) >> int(31u));
                v803 = (v794 ? v802 : v780);
                bool v804 = (v793 == v796);
                uint v805 = (v798 & 524287u);
                uint v806 = (v794 ? v805 : v788);
                uint v807 = (v803 ^ 4294967295u);
                uint v808 = (v803 & v791);
                uint v809 = (v807 & v776);
                uint v810 = (v808 | v809);
                v811 = (v794 ? v810 : v776);
                bool v812 = (v794 && v804);
                uint v813 = (v812 ? v806 : v798);
                v814 = (v794 ? v813 : v758);
                uint v815 = (v812 ? 4u : 3u);
                v816 = (v794 ? v815 : v788);
                if (v794) {
                    v1031 = v814;
                    v1032 = v811;
                    v1033 = v816;
                    v1034 = v778;
                    v1035 = v791;
                    v1036 = v803;
                    _pc = 1030u;
                } else {
                    _pc = 817u;
                }
            }
            if (_pc == 817u) {
                bool v818 = (0u != v793);
                if (v818) {
                    _pc = 820u;
                } else {
                    v1031 = v814;
                    v1032 = v811;
                    v1033 = 0u;
                    v1034 = v778;
                    v1035 = v791;
                    v1036 = v803;
                    _pc = 1030u;
                }
            }
            if (_pc == 820u) {
                uint v821 = (2044u & v814);
                uint64_t v822 = uint64_t(v777);
                uint64_t v823 = (v822 << 8ull);
                v824 = uint(v823);
                uint64_t v825 = (v823 >> 32ull);
                v826 = uint(v825);
                v827 = (262144u | v821);
                bool v828 = (0u == v778);
                if (v828) {
                    _pc = 830u;
                } else {
                    v889 = v778;
                    v890 = v803;
                    _pc = 888u;
                }
            }
            if (_pc == 830u) {
                v831 = (52u | v824);
                v832 = (56u | v824);
                uint v833 = (v831 >> 16u);
                uint v834 = (v826 & 255u);
                v835 = (v834 << 16u);
                uint v836 = (v833 | v835);
                v837 = min(v836, 2097151u);
                uint v838 = (v837 << 3u);
                float4 v839 = float4(asfloat(g_srv_t254.Load2(v838)), 0.0f, 0.0f);
                float v840 = v839.x;
                float v841 = v839.y;
                uint v842 = asuint(v840);
                v843 = asuint(v841);
                v844 = (v842 & 2147483647u);
                bool v845 = (v844 == 0u);
                if (v845) {
                    _pc = 846u;
                } else {
                    _pc = 850u;
                }
            }
            if (_pc == 846u) {
                uint v847 = (v837 % 4095u);
                uint v848 = (v847 + 1u);
                uint v849 = (v848 << 2u);
                g_uav_u253.Store(v849, v837);
                _pc = 850u;
            }
            if (_pc == 850u) {
                uint v851 = (v29 + v844);
                v852 = min(v851, 2097151u);
                uint v855 = (v831 & 65535u);
                uint v856 = (v843 + v855);
                float4 v857 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v852)).Load(v856)), 0.0f, 0.0f, 0.0f);
                float v858 = v857.x;
                v859 = asuint(v858);
                uint v860 = (v832 >> 16u);
                uint v861 = (v860 | v835);
                v862 = min(v861, 2097151u);
                uint v863 = (v862 << 3u);
                float4 v864 = float4(asfloat(g_srv_t254.Load2(v863)), 0.0f, 0.0f);
                float v865 = v864.x;
                float v866 = v864.y;
                uint v867 = asuint(v865);
                v868 = asuint(v866);
                v869 = (v867 & 2147483647u);
                bool v870 = (v869 == 0u);
                if (v870) {
                    _pc = 871u;
                } else {
                    _pc = 875u;
                }
            }
            if (_pc == 871u) {
                uint v872 = (v862 % 4095u);
                uint v873 = (v872 + 1u);
                uint v874 = (v873 << 2u);
                g_uav_u253.Store(v874, v862);
                _pc = 875u;
            }
            if (_pc == 875u) {
                uint v876 = (v29 + v869);
                v877 = min(v876, 2097151u);
                uint v880 = (v832 & 65535u);
                uint v881 = (v868 + v880);
                float4 v882 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v877)).Load(v881)), 0.0f, 0.0f, 0.0f);
                float v883 = v882.x;
                uint v884 = asuint(v883);
                uint v885 = (v859 >> 6u);
                uint v886 = (v884 >> 2u);
                v887 = (v885 - v886);
                v889 = v887;
                v890 = v832;
                _pc = 888u;
            }
            if (_pc == 888u) {
                uint v891 = (v811 >> 3u);
                uint v892 = (v891 - v889);
                uint v893 = (v892 << 2u);
                v894 = (v893 + v824);
                bool v895 = (v894 < v893);
                uint v896 = (v895 ? 1u : 0u);
                uint v897 = (v826 + v896);
                uint v898 = (v894 >> 16u);
                uint v899 = (v897 & 255u);
                uint v900 = (v899 << 16u);
                uint v901 = (v898 | v900);
                v902 = min(v901, 2097151u);
                uint v903 = (v902 << 3u);
                float4 v904 = float4(asfloat(g_srv_t254.Load2(v903)), 0.0f, 0.0f);
                float v905 = v904.x;
                float v906 = v904.y;
                uint v907 = asuint(v905);
                v908 = asuint(v906);
                v909 = (v907 & 2147483647u);
                bool v910 = (v909 == 0u);
                if (v910) {
                    _pc = 911u;
                } else {
                    _pc = 915u;
                }
            }
            if (_pc == 911u) {
                uint v912 = (v902 % 4095u);
                uint v913 = (v912 + 1u);
                uint v914 = (v913 << 2u);
                g_uav_u253.Store(v914, v902);
                _pc = 915u;
            }
            if (_pc == 915u) {
                uint v916 = (v29 + v909);
                v917 = min(v916, 2097151u);
                uint v920 = (v894 & 65535u);
                uint v921 = (v908 + v920);
                float4 v922 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v917)).Load(v921)), 0.0f, 0.0f, 0.0f);
                float v923 = v922.x;
                v924 = asuint(v923);
                bool v925 = (int(1u) > int(v924));
                if (v925) {
                    _pc = 927u;
                } else {
                    v1031 = v827;
                    v1032 = v811;
                    v1033 = 3u;
                    v1034 = v889;
                    v1035 = v924;
                    v1036 = v890;
                    _pc = 1030u;
                }
            }
            if (_pc == 927u) {
                bool v928 = (int(0u) < int(v757));
                if (v928) {
                    _pc = 930u;
                } else {
                    v1026 = 0u;
                    v1027 = v889;
                    v1028 = v924;
                    _pc = 1025u;
                }
            }
            if (_pc == 930u) {
                bool v944 = (v943 == 0u);
                if (v944) {
                    _pc = 945u;
                } else {
                    _pc = 949u;
                }
            }
            if (_pc == 945u) {
                uint v946 = (v936 % 4095u);
                uint v947 = (v946 + 1u);
                uint v948 = (v947 << 2u);
                g_uav_u253.Store(v948, v936);
                _pc = 949u;
            }
            if (_pc == 949u) {
                float4 v956 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v951)).Load(v955)), 0.0f, 0.0f, 0.0f);
                float v957 = v956.x;
                v958 = asuint(v957);
                bool v969 = (v968 == 0u);
                if (v969) {
                    _pc = 970u;
                } else {
                    _pc = 974u;
                }
            }
            if (_pc == 970u) {
                uint v971 = (v961 % 4095u);
                uint v972 = (v971 + 1u);
                uint v973 = (v972 << 2u);
                g_uav_u253.Store(v973, v961);
                _pc = 974u;
            }
            if (_pc == 974u) {
                float4 v981 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v976)).Load(v980)), 0.0f, 0.0f, 0.0f);
                float v982 = v981.x;
                v983 = asuint(v982);
                uint v984 = (v757 >> 3u);
                uint64_t v985 = uint64_t(v984);
                uint64_t v986 = (v985 << 6ull);
                uint v987 = uint(v986);
                uint64_t v988 = (v986 >> 32ull);
                uint v989 = uint(v988);
                v990 = (v933 + v987);
                bool v991 = (v990 < v933);
                uint v992 = (v698 + v989);
                uint v993 = (v991 ? 1u : 0u);
                uint v994 = (v992 + v993);
                uint v995 = (v990 >> 16u);
                uint v996 = (v994 & 255u);
                uint v997 = (v996 << 16u);
                uint v998 = (v995 | v997);
                v999 = min(v998, 2097151u);
                uint v1000 = (v999 << 3u);
                float4 v1001 = float4(asfloat(g_srv_t254.Load2(v1000)), 0.0f, 0.0f);
                float v1002 = v1001.x;
                float v1003 = v1001.y;
                uint v1004 = asuint(v1002);
                v1005 = asuint(v1003);
                v1006 = (v1004 & 2147483647u);
                bool v1007 = (v1006 == 0u);
                if (v1007) {
                    _pc = 1008u;
                } else {
                    _pc = 1012u;
                }
            }
            if (_pc == 1008u) {
                uint v1009 = (v999 % 4095u);
                uint v1010 = (v1009 + 1u);
                uint v1011 = (v1010 << 2u);
                g_uav_u253.Store(v1011, v999);
                _pc = 1012u;
            }
            if (_pc == 1012u) {
                uint v1013 = (v29 + v1006);
                v1014 = min(v1013, 2097151u);
                uint v1017 = (v990 & 65535u);
                uint v1018 = (v1005 + v1017);
                float4 v1019 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1014)).Load(v1018)), 0.0f, 0.0f, 0.0f);
                float v1020 = v1019.x;
                v1021 = asuint(v1020);
                uint v1022 = (v958 >> 6u);
                uint v1023 = (v983 >> 2u);
                v1024 = (v1022 - v1023);
                v1026 = 4u;
                v1027 = v1024;
                v1028 = v1021;
                _pc = 1025u;
            }
            if (_pc == 1025u) {
                v1031 = v827;
                v1032 = v757;
                v1033 = v1026;
                v1034 = v1027;
                v1035 = v1028;
                v1036 = v890;
                _pc = 1030u;
            }
            if (_pc == 1030u) {
                v1037 = (v753 + 1u);
                bool v1038 = (v520 <= v1037);
                uint v1039 = (v1038 ? 1u : 0u);
                uint v1040 = (v1039 & 1u);
                uint v1041 = (v1038 ? 0u : v1033);
                bool v1042 = (1u == v1040);
                v1043 = (v1042 ? 4294967295u : 0u);
                bool v1044 = (4u == v1041);
                v1045 = (v1044 ? v748 : v777);
                v1046 = (v1044 ? v238 : v760);
                v1047 = (v1044 ? v249 : v766);
                v1048 = (v1044 ? v254 : v770);
                v1049 = (v1044 ? v738 : v767);
                v1050 = (v1044 ? v740 : v769);
                v1051 = (v1044 ? v736 : v775);
                v1052 = (v1044 ? 3u : v1041);
                v1053 = (v1044 ? 0u : v757);
                bool v1054 = (3u == v1052);
                if (v1054) {
                    _pc = 1056u;
                } else {
                    v2514 = v754;
                    v2515 = v755;
                    v2516 = v756;
                    v2517 = v1053;
                    v2518 = v1031;
                    v2519 = v759;
                    v2520 = v1046;
                    v2521 = v761;
                    v2522 = v762;
                    v2523 = v763;
                    v2524 = v764;
                    v2525 = v765;
                    v2526 = v1047;
                    v2527 = v1049;
                    v2528 = v768;
                    v2529 = v1050;
                    v2530 = v1048;
                    v2531 = v771;
                    v2532 = v772;
                    v2533 = v773;
                    v2534 = v774;
                    v2535 = v1051;
                    v2536 = v1032;
                    v2537 = v1045;
                    v2538 = v1052;
                    v2539 = v1034;
                    v2540 = v1035;
                    v2541 = v1036;
                    v2542 = v781;
                    v2543 = v782;
                    v2544 = v783;
                    v2545 = v784;
                    _pc = 2513u;
                }
            }
            if (_pc == 1056u) {
                v1057 = asfloat(v1046);
                v1058 = (1.0f / v1057);
                uint v1059 = reversebits(1u);
                v1060 = uint64_t(v1045);
                uint64_t v1061 = (v1060 << 5ull);
                uint v1062 = uint(v1061);
                uint64_t v1063 = (v1061 >> 32ull);
                uint v1064 = uint(v1063);
                v1065 = asfloat(v1047);
                v1066 = (1.0f / v1065);
                v1067 = (6u & v1035);
                v1068 = asfloat(v1048);
                v1069 = (1.0f / v1068);
                v1070 = (v1062 + v1035);
                bool v1071 = (v1070 < v1062);
                uint v1072 = (v1071 ? 1u : 0u);
                uint v1073 = (v1064 + v1072);
                v1074 = asfloat(v762);
                v1075 = asfloat(v1049);
                v1076 = asfloat(v1050);
                v1077 = asfloat(v1051);
                uint v1078 = (v1059 & 255u);
                uint64_t v1079 = uint64_t(v1078);
                uint64_t v1080 = (v1079 << 32ull);
                uint64_t v1081 = (v1080 << 8ull);
                uint64_t v1082 = uint64_t(v1070);
                uint64_t v1083 = uint64_t(v1073);
                uint64_t v1084 = (v1083 << 32ull);
                uint64_t v1085 = (v1082 | v1084);
                uint64_t v1086 = (v1085 >> 3ull);
                uint64_t v1087 = (v1086 << 6ull);
                uint64_t v1088 = (v1081 + v1087);
                v1089 = uint(v1088);
                uint64_t v1090 = (v1088 >> 32ull);
                v1091 = uint(v1090);
                uint v1092 = (v1089 >> 16u);
                uint v1093 = (v1091 & 255u);
                uint v1094 = (v1093 << 16u);
                uint v1095 = (v1092 | v1094);
                v1096 = min(v1095, 2097151u);
                uint v1097 = (v1096 << 3u);
                float4 v1098 = float4(asfloat(g_srv_t254.Load2(v1097)), 0.0f, 0.0f);
                float v1099 = v1098.x;
                float v1100 = v1098.y;
                uint v1101 = asuint(v1099);
                v1102 = asuint(v1100);
                v1103 = (v1101 & 2147483647u);
                bool v1104 = (v1103 == 0u);
                if (v1104) {
                    _pc = 1105u;
                } else {
                    _pc = 1109u;
                }
            }
            if (_pc == 1105u) {
                uint v1106 = (v1096 % 4095u);
                uint v1107 = (v1106 + 1u);
                uint v1108 = (v1107 << 2u);
                g_uav_u253.Store(v1108, v1096);
                _pc = 1109u;
            }
            if (_pc == 1109u) {
                v1110 = (v1103 != 0u);
                uint v1111 = (v29 + v1103);
                v1112 = min(v1111, 2097151u);
                uint v1115 = (v1089 & 65535u);
                v1116 = (v1102 + v1115);
                v1117 = (v1070 & 7u);
                uint v1118 = (v1070 & 6u);
                bool v1119 = (v1118 == 4u);
                v1120 = (v1117 < 4u);
                if (v1119) {
                    _pc = 1282u;
                } else {
                    _pc = 1121u;
                }
            }
            if (_pc == 1121u) {
                if (v1120) {
                    _pc = 1122u;
                } else {
                    v1624 = 2139095040u;
                    v1625 = 1065353216u;
                    v1626 = 0u;
                    v1627 = 0u;
                    _pc = 1623u;
                }
            }
            if (_pc == 1282u) {
                float4 v1283 = asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load4(v1116));
                float v1284 = v1283.x;
                v1285 = asuint(v1284);
                float v1286 = v1283.y;
                v1287 = asuint(v1286);
                float v1288 = v1283.z;
                v1289 = asuint(v1288);
                float v1290 = v1283.w;
                v1291 = asuint(v1290);
                bool v1292 = (v1117 == 5u);
                if (v1292) {
                    _pc = 1360u;
                } else {
                    _pc = 1293u;
                }
            }
            if (_pc == 1122u) {
                uint v1123 = (v1116 + 60u);
                float4 v1124 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load(v1123)), 0.0f, 0.0f, 0.0f);
                float v1125 = v1124.x;
                uint v1126 = asuint(v1125);
                uint v1127 = (v1117 << 3u);
                uint v1128 = (v1126 >> v1127);
                uint v1129 = (v1128 & 3u);
                uint v1130 = (v1128 >> 2u);
                uint v1131 = (v1130 & 3u);
                uint v1132 = (3u - v1129);
                uint v1133 = (v1132 - v1131);
                uint v1134 = (v1133 & 3u);
                bool v1135 = (v1117 == 0u);
                bool v1136 = (v1117 == 1u);
                bool v1137 = (v1117 == 2u);
                uint v1138 = (v1137 ? 1074u : 66u);
                uint v1139 = (v1136 ? 561u : v1138);
                uint v1140 = (v1135 ? 528u : v1139);
                uint v1141 = (v1134 << 2u);
                uint v1142 = (v1140 >> v1141);
                uint v1143 = (v1142 & 15u);
                uint v1144 = (v1143 * 12u);
                uint v1145 = (v1116 + v1144);
                float4 v1146 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load3(v1145)), 0.0f);
                float v1147 = v1146.x;
                float v1148 = v1146.y;
                float v1149 = v1146.z;
                float v1150 = (v1147 - v1075);
                float v1151 = (v1148 - v1076);
                float v1152 = (v1149 - v1077);
                uint v1153 = (v1129 << 2u);
                uint v1154 = (v1140 >> v1153);
                uint v1155 = (v1154 & 15u);
                uint v1156 = (v1155 * 12u);
                uint v1157 = (v1116 + v1156);
                float4 v1158 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load3(v1157)), 0.0f);
                float v1159 = v1158.x;
                float v1160 = v1158.y;
                float v1161 = v1158.z;
                float v1162 = (v1159 - v1075);
                float v1163 = (v1160 - v1076);
                float v1164 = (v1161 - v1077);
                uint v1165 = (v1131 << 2u);
                uint v1166 = (v1140 >> v1165);
                uint v1167 = (v1166 & 15u);
                uint v1168 = (v1167 * 12u);
                uint v1169 = (v1116 + v1168);
                float4 v1170 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load3(v1169)), 0.0f);
                float v1171 = v1170.x;
                float v1172 = v1170.y;
                float v1173 = v1170.z;
                float v1174 = (v1171 - v1075);
                float v1175 = (v1172 - v1076);
                float v1176 = (v1173 - v1077);
                float v1177 = abs(v1057);
                float v1178 = abs(v1065);
                float v1179 = abs(v1068);
                bool v1180 = (v1177 >= v1178);
                bool v1181 = (v1177 >= v1179);
                bool v1182 = (v1178 >= v1179);
                bool v1183 = (v1180 && v1181);
                bool v1184 = (v1180 != true);
                bool v1185 = (v1184 && v1182);
                float v1186 = (v1185 ? v1065 : v1068);
                float v1187 = (v1183 ? v1057 : v1186);
                bool v1188 = (v1187 < 0.0f);
                float v1189 = (v1185 ? v1068 : v1057);
                float v1190 = (v1183 ? v1065 : v1189);
                float v1191 = (v1185 ? v1057 : v1065);
                float v1192 = (v1183 ? v1068 : v1191);
                float v1193 = (v1188 ? v1192 : v1190);
                float v1194 = (v1188 ? v1190 : v1192);
                float v1195 = (v1185 ? v1066 : v1069);
                float v1196 = (v1183 ? v1058 : v1195);
                float v1197 = (v1193 * v1196);
                float v1198 = (v1194 * v1196);
                float v1199 = (v1185 ? v1152 : v1150);
                float v1200 = (v1183 ? v1151 : v1199);
                float v1201 = (v1185 ? v1150 : v1151);
                float v1202 = (v1183 ? v1152 : v1201);
                float v1203 = (v1188 ? v1202 : v1200);
                float v1204 = (v1188 ? v1200 : v1202);
                float v1205 = (v1185 ? v1151 : v1152);
                float v1206 = (v1183 ? v1150 : v1205);
                float v1207 = (v1197 * v1206);
                float v1208 = (v1203 - v1207);
                float v1209 = (v1198 * v1206);
                float v1210 = (v1204 - v1209);
                float v1211 = (v1196 * v1206);
                float v1212 = (v1185 ? v1164 : v1162);
                float v1213 = (v1183 ? v1163 : v1212);
                float v1214 = (v1185 ? v1162 : v1163);
                float v1215 = (v1183 ? v1164 : v1214);
                float v1216 = (v1188 ? v1215 : v1213);
                float v1217 = (v1188 ? v1213 : v1215);
                float v1218 = (v1185 ? v1163 : v1164);
                float v1219 = (v1183 ? v1162 : v1218);
                float v1220 = (v1197 * v1219);
                float v1221 = (v1216 - v1220);
                float v1222 = (v1198 * v1219);
                float v1223 = (v1217 - v1222);
                float v1224 = (v1196 * v1219);
                float v1225 = (v1185 ? v1176 : v1174);
                float v1226 = (v1183 ? v1175 : v1225);
                float v1227 = (v1185 ? v1174 : v1175);
                float v1228 = (v1183 ? v1176 : v1227);
                float v1229 = (v1188 ? v1228 : v1226);
                float v1230 = (v1188 ? v1226 : v1228);
                float v1231 = (v1185 ? v1175 : v1176);
                float v1232 = (v1183 ? v1174 : v1231);
                float v1233 = (v1197 * v1232);
                float v1234 = (v1229 - v1233);
                float v1235 = (v1198 * v1232);
                float v1236 = (v1230 - v1235);
                float v1237 = (v1196 * v1232);
                float v1238 = (v1234 * v1223);
                float v1239 = (v1236 * v1221);
                float v1240 = (v1238 - v1239);
                float v1241 = (v1208 * v1236);
                float v1242 = (v1210 * v1234);
                float v1243 = (v1241 - v1242);
                float v1244 = (v1221 * v1210);
                float v1245 = (v1223 * v1208);
                float v1246 = (v1244 - v1245);
                bool v1247 = (v1240 < 0.0f);
                bool v1248 = (v1243 < 0.0f);
                bool v1249 = (v1246 < 0.0f);
                bool v1250 = (v1247 || v1248);
                bool v1251 = (v1250 || v1249);
                bool v1252 = (v1240 > 0.0f);
                bool v1253 = (v1243 > 0.0f);
                bool v1254 = (v1246 > 0.0f);
                bool v1255 = (v1252 || v1253);
                bool v1256 = (v1255 || v1254);
                bool v1257 = (v1251 && v1256);
                bool v1258 = (v1257 != true);
                float v1259 = (v1243 + v1246);
                float v1260 = (v1240 + v1259);
                float v1261 = (v1240 * v1211);
                float v1262 = (v1243 * v1224);
                float v1263 = (v1261 + v1262);
                float v1264 = (v1246 * v1237);
                float v1265 = (v1263 + v1264);
                bool v1266 = (v1260 > 0.0f);
                bool v1267 = (v1265 >= 0.0f);
                bool v1268 = (v1266 && v1267);
                bool v1269 = (v1260 < 0.0f);
                bool v1270 = (v1265 <= 0.0f);
                bool v1271 = (v1269 && v1270);
                bool v1272 = (v1268 || v1271);
                bool v1273 = (v1258 && v1272);
                float v1274 = (v1273 ? v1265 : asfloat(0x7f800000u));
                v1275 = asuint(v1274);
                float v1276 = (v1273 ? v1260 : 1.0f);
                v1277 = asuint(v1276);
                float v1278 = (v1273 ? v1243 : 0.0f);
                v1279 = asuint(v1278);
                float v1280 = (v1273 ? v1246 : 0.0f);
                v1281 = asuint(v1280);
                v1624 = v1275;
                v1625 = v1277;
                v1626 = v1279;
                v1627 = v1281;
                _pc = 1623u;
            }
            if (_pc == 1293u) {
                uint v1294 = (v1116 + 16u);
                float4 v1295 = asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load4(v1294));
                float v1296 = v1295.x;
                uint v1297 = asuint(v1296);
                float v1298 = v1295.y;
                uint v1299 = asuint(v1298);
                float v1300 = v1295.z;
                uint v1301 = asuint(v1300);
                float v1302 = v1295.w;
                uint v1303 = asuint(v1302);
                uint v1304 = (v1116 + 32u);
                float4 v1305 = asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load4(v1304));
                float v1306 = v1305.x;
                uint v1307 = asuint(v1306);
                float v1308 = v1305.y;
                uint v1309 = asuint(v1308);
                float v1310 = v1305.z;
                uint v1311 = asuint(v1310);
                float v1312 = v1305.w;
                uint v1313 = asuint(v1312);
                uint v1314 = (v1116 + 48u);
                float4 v1315 = asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load4(v1314));
                float v1316 = v1315.x;
                uint v1317 = asuint(v1316);
                float v1318 = v1315.y;
                uint v1319 = asuint(v1318);
                float v1320 = v1315.z;
                uint v1321 = asuint(v1320);
                float v1322 = v1315.w;
                uint v1323 = asuint(v1322);
                v1324 = f16tof32(v1297);
                uint v1325 = (v1297 >> 16u);
                v1326 = f16tof32(v1325);
                v1327 = f16tof32(v1299);
                uint v1328 = (v1299 >> 16u);
                v1329 = f16tof32(v1328);
                v1330 = f16tof32(v1301);
                uint v1331 = (v1301 >> 16u);
                v1332 = f16tof32(v1331);
                v1333 = f16tof32(v1303);
                uint v1334 = (v1303 >> 16u);
                v1335 = f16tof32(v1334);
                v1336 = f16tof32(v1307);
                uint v1337 = (v1307 >> 16u);
                v1338 = f16tof32(v1337);
                v1339 = f16tof32(v1309);
                uint v1340 = (v1309 >> 16u);
                v1341 = f16tof32(v1340);
                v1342 = f16tof32(v1311);
                uint v1343 = (v1311 >> 16u);
                v1344 = f16tof32(v1343);
                v1345 = f16tof32(v1313);
                uint v1346 = (v1313 >> 16u);
                v1347 = f16tof32(v1346);
                v1348 = f16tof32(v1317);
                uint v1349 = (v1317 >> 16u);
                v1350 = f16tof32(v1349);
                v1351 = f16tof32(v1319);
                uint v1352 = (v1319 >> 16u);
                v1353 = f16tof32(v1352);
                v1354 = f16tof32(v1321);
                uint v1355 = (v1321 >> 16u);
                v1356 = f16tof32(v1355);
                v1357 = f16tof32(v1323);
                uint v1358 = (v1323 >> 16u);
                v1359 = f16tof32(v1358);
                v1426 = v1110;
                v1427 = v1324;
                v1428 = v1326;
                v1429 = v1327;
                v1430 = v1329;
                v1431 = v1330;
                v1432 = v1332;
                v1433 = v1333;
                v1434 = v1335;
                v1435 = v1336;
                v1436 = v1338;
                v1437 = v1339;
                v1438 = v1341;
                v1439 = v1342;
                v1440 = v1344;
                v1441 = v1345;
                v1442 = v1347;
                v1443 = v1348;
                v1444 = v1350;
                v1445 = v1351;
                v1446 = v1353;
                v1447 = v1354;
                v1448 = v1356;
                v1449 = v1357;
                v1450 = v1359;
                _pc = 1425u;
            }
            if (_pc == 1360u) {
                uint v1361 = (v1116 + 16u);
                float4 v1362 = asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load4(v1361));
                v1363 = v1362.x;
                v1364 = v1362.y;
                v1365 = v1362.z;
                v1366 = v1362.w;
                uint v1367 = (v1116 + 32u);
                float4 v1368 = asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load4(v1367));
                v1369 = v1368.x;
                v1370 = v1368.y;
                v1371 = v1368.z;
                v1372 = v1368.w;
                uint v1373 = (v1116 + 48u);
                float4 v1374 = asfloat(heap_rwbab(NonUniformResourceIndex(v1112)).Load4(v1373));
                v1375 = v1374.x;
                v1376 = v1374.y;
                v1377 = v1374.z;
                v1378 = v1374.w;
                v1379 = (v1089 + 64u);
                bool v1380 = (v1379 < v1089);
                uint v1381 = (v1380 ? 1u : 0u);
                uint v1382 = (v1091 + v1381);
                uint v1383 = (v1379 >> 16u);
                uint v1384 = (v1382 & 255u);
                uint v1385 = (v1384 << 16u);
                uint v1386 = (v1383 | v1385);
                v1387 = min(v1386, 2097151u);
                uint v1388 = (v1387 << 3u);
                float4 v1389 = float4(asfloat(g_srv_t254.Load2(v1388)), 0.0f, 0.0f);
                float v1390 = v1389.x;
                float v1391 = v1389.y;
                uint v1392 = asuint(v1390);
                v1393 = asuint(v1391);
                v1394 = (v1392 & 2147483647u);
                bool v1395 = (v1394 == 0u);
                if (v1395) {
                    _pc = 1396u;
                } else {
                    _pc = 1400u;
                }
            }
            if (_pc == 1396u) {
                uint v1397 = (v1387 % 4095u);
                uint v1398 = (v1397 + 1u);
                uint v1399 = (v1398 << 2u);
                g_uav_u253.Store(v1399, v1387);
                _pc = 1400u;
            }
            if (_pc == 1400u) {
                v1401 = (v1394 != 0u);
                uint v1402 = (v29 + v1394);
                v1403 = min(v1402, 2097151u);
                uint v1406 = (v1379 & 65535u);
                uint v1407 = (v1393 + v1406);
                float4 v1408 = asfloat(heap_rwbab(NonUniformResourceIndex(v1403)).Load4(v1407));
                v1409 = v1408.x;
                v1410 = v1408.y;
                v1411 = v1408.z;
                v1412 = v1408.w;
                uint v1413 = (v1407 + 16u);
                float4 v1414 = asfloat(heap_rwbab(NonUniformResourceIndex(v1403)).Load4(v1413));
                v1415 = v1414.x;
                v1416 = v1414.y;
                v1417 = v1414.z;
                v1418 = v1414.w;
                uint v1419 = (v1407 + 32u);
                float4 v1420 = asfloat(heap_rwbab(NonUniformResourceIndex(v1403)).Load4(v1419));
                v1421 = v1420.x;
                v1422 = v1420.y;
                v1423 = v1420.z;
                v1424 = v1420.w;
                v1426 = v1401;
                v1427 = v1363;
                v1428 = v1364;
                v1429 = v1365;
                v1430 = v1366;
                v1431 = v1369;
                v1432 = v1370;
                v1433 = v1371;
                v1434 = v1372;
                v1435 = v1375;
                v1436 = v1376;
                v1437 = v1377;
                v1438 = v1378;
                v1439 = v1409;
                v1440 = v1410;
                v1441 = v1411;
                v1442 = v1412;
                v1443 = v1415;
                v1444 = v1416;
                v1445 = v1417;
                v1446 = v1418;
                v1447 = v1421;
                v1448 = v1422;
                v1449 = v1423;
                v1450 = v1424;
                _pc = 1425u;
            }
            if (_pc == 1425u) {
                bool v1451 = (v1110 && v1426);
                float v1452 = max(v1058, asfloat(0xff7fffffu));
                float v1453 = min(v1452, asfloat(0x7f7fffffu));
                float v1454 = max(v1066, asfloat(0xff7fffffu));
                float v1455 = min(v1454, asfloat(0x7f7fffffu));
                float v1456 = max(v1069, asfloat(0xff7fffffu));
                float v1457 = min(v1456, asfloat(0x7f7fffffu));
                float v1458 = (v1427 - v1075);
                float v1459 = (v1458 * v1453);
                float v1460 = (v1430 - v1075);
                float v1461 = (v1460 * v1453);
                float v1462 = min(v1459, v1461);
                float v1463 = max(v1459, v1461);
                float v1464 = (v1428 - v1076);
                float v1465 = (v1464 * v1455);
                float v1466 = (v1431 - v1076);
                float v1467 = (v1466 * v1455);
                float v1468 = min(v1465, v1467);
                float v1469 = max(v1465, v1467);
                float v1470 = (v1429 - v1077);
                float v1471 = (v1470 * v1457);
                float v1472 = (v1432 - v1077);
                float v1473 = (v1472 * v1457);
                float v1474 = min(v1471, v1473);
                float v1475 = max(v1471, v1473);
                float v1476 = max(v1462, v1468);
                float v1477 = max(v1476, v1474);
                float v1478 = min(v1463, v1469);
                float v1479 = min(v1478, v1475);
                float v1480 = max(v1477, 0.0f);
                bool v1481 = (v1479 >= v1480);
                bool v1482 = (v1477 < v1074);
                uint v1483 = asuint(v1427);
                uint v1484 = (v1483 & 2147483647u);
                bool v1485 = (v1484 > 2139095040u);
                bool v1486 = (v1485 != true);
                bool v1487 = (v1481 && v1482);
                bool v1488 = (v1487 && v1486);
                bool v1489 = (v1285 != 4294967295u);
                bool v1490 = (v1488 && v1489);
                bool v1491 = (v1490 && v1110);
                uint v1492 = (v1491 ? v1285 : 4294967295u);
                float v1493 = (v1491 ? v1477 : asfloat(0x7f800000u));
                float v1494 = (v1433 - v1075);
                float v1495 = (v1494 * v1453);
                float v1496 = (v1436 - v1075);
                float v1497 = (v1496 * v1453);
                float v1498 = min(v1495, v1497);
                float v1499 = max(v1495, v1497);
                float v1500 = (v1434 - v1076);
                float v1501 = (v1500 * v1455);
                float v1502 = (v1437 - v1076);
                float v1503 = (v1502 * v1455);
                float v1504 = min(v1501, v1503);
                float v1505 = max(v1501, v1503);
                float v1506 = (v1435 - v1077);
                float v1507 = (v1506 * v1457);
                float v1508 = (v1438 - v1077);
                float v1509 = (v1508 * v1457);
                float v1510 = min(v1507, v1509);
                float v1511 = max(v1507, v1509);
                float v1512 = max(v1498, v1504);
                float v1513 = max(v1512, v1510);
                float v1514 = min(v1499, v1505);
                float v1515 = min(v1514, v1511);
                float v1516 = max(v1513, 0.0f);
                bool v1517 = (v1515 >= v1516);
                bool v1518 = (v1513 < v1074);
                uint v1519 = asuint(v1433);
                uint v1520 = (v1519 & 2147483647u);
                bool v1521 = (v1520 > 2139095040u);
                bool v1522 = (v1521 != true);
                bool v1523 = (v1517 && v1518);
                bool v1524 = (v1523 && v1522);
                bool v1525 = (v1287 != 4294967295u);
                bool v1526 = (v1524 && v1525);
                bool v1527 = (v1526 && v1110);
                uint v1528 = (v1527 ? v1287 : 4294967295u);
                float v1529 = (v1527 ? v1513 : asfloat(0x7f800000u));
                float v1530 = (v1439 - v1075);
                float v1531 = (v1530 * v1453);
                float v1532 = (v1442 - v1075);
                float v1533 = (v1532 * v1453);
                float v1534 = min(v1531, v1533);
                float v1535 = max(v1531, v1533);
                float v1536 = (v1440 - v1076);
                float v1537 = (v1536 * v1455);
                float v1538 = (v1443 - v1076);
                float v1539 = (v1538 * v1455);
                float v1540 = min(v1537, v1539);
                float v1541 = max(v1537, v1539);
                float v1542 = (v1441 - v1077);
                float v1543 = (v1542 * v1457);
                float v1544 = (v1444 - v1077);
                float v1545 = (v1544 * v1457);
                float v1546 = min(v1543, v1545);
                float v1547 = max(v1543, v1545);
                float v1548 = max(v1534, v1540);
                float v1549 = max(v1548, v1546);
                float v1550 = min(v1535, v1541);
                float v1551 = min(v1550, v1547);
                float v1552 = max(v1549, 0.0f);
                bool v1553 = (v1551 >= v1552);
                bool v1554 = (v1549 < v1074);
                uint v1555 = asuint(v1439);
                uint v1556 = (v1555 & 2147483647u);
                bool v1557 = (v1556 > 2139095040u);
                bool v1558 = (v1557 != true);
                bool v1559 = (v1553 && v1554);
                bool v1560 = (v1559 && v1558);
                bool v1561 = (v1289 != 4294967295u);
                bool v1562 = (v1560 && v1561);
                bool v1563 = (v1562 && v1451);
                uint v1564 = (v1563 ? v1289 : 4294967295u);
                float v1565 = (v1563 ? v1549 : asfloat(0x7f800000u));
                float v1566 = (v1445 - v1075);
                float v1567 = (v1566 * v1453);
                float v1568 = (v1448 - v1075);
                float v1569 = (v1568 * v1453);
                float v1570 = min(v1567, v1569);
                float v1571 = max(v1567, v1569);
                float v1572 = (v1446 - v1076);
                float v1573 = (v1572 * v1455);
                float v1574 = (v1449 - v1076);
                float v1575 = (v1574 * v1455);
                float v1576 = min(v1573, v1575);
                float v1577 = max(v1573, v1575);
                float v1578 = (v1447 - v1077);
                float v1579 = (v1578 * v1457);
                float v1580 = (v1450 - v1077);
                float v1581 = (v1580 * v1457);
                float v1582 = min(v1579, v1581);
                float v1583 = max(v1579, v1581);
                float v1584 = max(v1570, v1576);
                float v1585 = max(v1584, v1582);
                float v1586 = min(v1571, v1577);
                float v1587 = min(v1586, v1583);
                float v1588 = max(v1585, 0.0f);
                bool v1589 = (v1587 >= v1588);
                bool v1590 = (v1585 < v1074);
                uint v1591 = asuint(v1445);
                uint v1592 = (v1591 & 2147483647u);
                bool v1593 = (v1592 > 2139095040u);
                bool v1594 = (v1593 != true);
                bool v1595 = (v1589 && v1590);
                bool v1596 = (v1595 && v1594);
                bool v1597 = (v1291 != 4294967295u);
                bool v1598 = (v1596 && v1597);
                bool v1599 = (v1598 && v1451);
                uint v1600 = (v1599 ? v1291 : 4294967295u);
                float v1601 = (v1599 ? v1585 : asfloat(0x7f800000u));
                bool v1602 = (v1529 < v1493);
                float v1603 = (v1602 ? v1529 : v1493);
                float v1604 = (v1602 ? v1493 : v1529);
                uint v1605 = (v1602 ? v1528 : v1492);
                uint v1606 = (v1602 ? v1492 : v1528);
                bool v1607 = (v1601 < v1565);
                float v1608 = (v1607 ? v1601 : v1565);
                float v1609 = (v1607 ? v1565 : v1601);
                uint v1610 = (v1607 ? v1600 : v1564);
                uint v1611 = (v1607 ? v1564 : v1600);
                bool v1612 = (v1608 < v1603);
                float v1613 = (v1612 ? v1603 : v1608);
                v1614 = (v1612 ? v1610 : v1605);
                uint v1615 = (v1612 ? v1605 : v1610);
                bool v1616 = (v1609 < v1604);
                float v1617 = (v1616 ? v1609 : v1604);
                uint v1618 = (v1616 ? v1611 : v1606);
                v1619 = (v1616 ? v1606 : v1611);
                bool v1620 = (v1613 < v1617);
                v1621 = (v1620 ? v1615 : v1618);
                v1622 = (v1620 ? v1618 : v1615);
                v1624 = v1614;
                v1625 = v1621;
                v1626 = v1622;
                v1627 = v1619;
                _pc = 1623u;
            }
            if (_pc == 1623u) {
                v1628 = (7u & v1035);
                bool v1629 = (4u != v1067);
                if (v1629) {
                    _pc = 1631u;
                } else {
                    v1691 = v755;
                    v1692 = v1053;
                    v1693 = v1046;
                    v1694 = v1047;
                    v1695 = v1049;
                    v1696 = v1050;
                    v1697 = v1048;
                    v1698 = v771;
                    v1699 = v772;
                    v1700 = v773;
                    v1701 = v774;
                    v1702 = v1051;
                    _pc = 1690u;
                }
            }
            if (_pc == 1631u) {
                uint v1632 = (v1035 >> 3u);
                uint64_t v1633 = (v1060 << 8ull);
                uint v1634 = uint(v1633);
                uint64_t v1635 = (v1633 >> 32ull);
                uint v1636 = uint(v1635);
                uint64_t v1637 = uint64_t(v1632);
                uint64_t v1638 = (v1637 << 6ull);
                uint v1639 = uint(v1638);
                uint64_t v1640 = (v1638 >> 32ull);
                uint v1641 = uint(v1640);
                uint v1642 = (v1634 + v1639);
                bool v1643 = (v1642 < v1634);
                uint v1644 = (v1636 + v1641);
                uint v1645 = (v1643 ? 1u : 0u);
                uint v1646 = (v1644 + v1645);
                v1647 = (6u == v1628);
                v1648 = (48u | v1642);
                v1649 = (v1647 ? v238 : v1046);
                v1650 = (v1647 ? v249 : v1047);
                uint v1651 = (v1648 >> 16u);
                uint v1652 = (v1646 & 255u);
                uint v1653 = (v1652 << 16u);
                uint v1654 = (v1651 | v1653);
                v1655 = min(v1654, 2097151u);
                uint v1656 = (v1655 << 3u);
                float4 v1657 = float4(asfloat(g_srv_t254.Load2(v1656)), 0.0f, 0.0f);
                float v1658 = v1657.x;
                float v1659 = v1657.y;
                uint v1660 = asuint(v1658);
                v1661 = asuint(v1659);
                v1662 = (v1660 & 2147483647u);
                bool v1663 = (v1662 == 0u);
                if (v1663) {
                    _pc = 1664u;
                } else {
                    _pc = 1668u;
                }
            }
            if (_pc == 1664u) {
                uint v1665 = (v1655 % 4095u);
                uint v1666 = (v1665 + 1u);
                uint v1667 = (v1666 << 2u);
                g_uav_u253.Store(v1667, v1655);
                _pc = 1668u;
            }
            if (_pc == 1668u) {
                uint v1669 = (v29 + v1662);
                v1670 = min(v1669, 2097151u);
                uint v1673 = (v1648 & 65535u);
                uint v1674 = (v1661 + v1673);
                float4 v1675 = asfloat(heap_rwbab(NonUniformResourceIndex(v1670)).Load4(v1674));
                float v1676 = v1675.x;
                v1677 = asuint(v1676);
                float v1678 = v1675.y;
                v1679 = asuint(v1678);
                float v1680 = v1675.z;
                v1681 = asuint(v1680);
                float v1682 = v1675.w;
                v1683 = asuint(v1682);
                v1684 = (v1647 ? v254 : v1048);
                v1685 = (v1647 ? v738 : v1049);
                v1686 = (v1647 ? v740 : v1050);
                v1687 = (v1647 ? v736 : v1051);
                v1688 = (v1647 ? v1035 : v1053);
                v1689 = (v1647 ? v755 : v1035);
                v1691 = v1689;
                v1692 = v1688;
                v1693 = v1649;
                v1694 = v1650;
                v1695 = v1685;
                v1696 = v1686;
                v1697 = v1684;
                v1698 = v1677;
                v1699 = v1679;
                v1700 = v1681;
                v1701 = v1683;
                v1702 = v1687;
                _pc = 1690u;
            }
            if (_pc == 1690u) {
                bool v1703 = (v783 < v782);
                v1704 = (v1703 ? v783 : v782);
                bool v1705 = (v1704 < v781);
                v1706 = (v1705 ? v1704 : v781);
                bool v1707 = (4294967295u != v1706);
                if (v1707) {
                    _pc = 1709u;
                } else {
                    v1745 = v1031;
                    _pc = 1744u;
                }
            }
            if (_pc == 1709u) {
                bool v1710 = (v783 > v782);
                v1711 = (v1710 ? v783 : v782);
                bool v1712 = (v1711 < v781);
                uint v1713 = (v1712 ? v1711 : v781);
                bool v1714 = (v1704 > v1713);
                v1715 = (v1714 ? v1704 : v1713);
                bool v1716 = (4294967295u != v1715);
                if (v1716) {
                    _pc = 1718u;
                } else {
                    v1738 = v1031;
                    _pc = 1737u;
                }
            }
            if (_pc == 1718u) {
                bool v1719 = (v1711 > v781);
                uint v1720 = (v1719 ? v1711 : v781);
                bool v1721 = (4294967295u != v1720);
                uint v1722 = (128u + v1031);
                v1723 = (v1721 ? v1722 : v1031);
                uint v1724 = (v1720 & 536870911u);
                v1725 = (v1721 ? v1724 : v1720);
                uint v1726 = (2044u & v1723);
                v1727 = (v1721 ? v1726 : v782);
                if (v1721) {
                    _pc = 1728u;
                } else {
                    _pc = 1731u;
                }
            }
            if (_pc == 1728u) {
                uint v1729 = (v1727 >> 2u);
                uint v1730 = v1729;
                lds[v1730] = v1725;
                _pc = 1731u;
            }
            if (_pc == 1731u) {
                v1732 = (128u + v1723);
                uint v1733 = (v1715 & 536870911u);
                uint v1734 = (2044u & v1732);
                uint v1735 = (v1734 >> 2u);
                uint v1736 = v1735;
                lds[v1736] = v1733;
                v1738 = v1732;
                _pc = 1737u;
            }
            if (_pc == 1737u) {
                v1739 = (128u + v1738);
                uint v1740 = (v1706 & 536870911u);
                uint v1741 = (2044u & v1739);
                uint v1742 = (v1741 >> 2u);
                uint v1743 = v1742;
                lds[v1743] = v1740;
                v1745 = v1739;
                _pc = 1744u;
            }
            if (_pc == 1744u) {
                bool v1746 = (6u == v1067);
                if (v1746) {
                    _pc = 1748u;
                } else {
                    v2127 = v1745;
                    v2128 = v1693;
                    v2129 = v1694;
                    v2130 = v1695;
                    v2131 = v768;
                    v2132 = v1696;
                    v2133 = v1697;
                    v2134 = v1702;
                    v2135 = v1032;
                    v2136 = v1045;
                    v2137 = v1034;
                    v2138 = v1035;
                    v2139 = v1628;
                    v2140 = v1067;
                    _pc = 2126u;
                }
            }
            if (_pc == 1748u) {
                uint v1749 = (3657433088u & v1698);
                v1750 = (7u != v1628);
                v1751 = (0u != v1749);
                bool v1752 = (v1751 != true);
                bool v1753 = (v1750 ? v1752 : true);
                if (v1753) {
                    v2112 = v1745;
                    v2113 = v1693;
                    v2114 = v1694;
                    v2115 = v1695;
                    v2116 = v768;
                    v2117 = v1696;
                    v2118 = v1697;
                    v2119 = v1702;
                    v2120 = v1032;
                    v2121 = v1045;
                    v2122 = 8u;
                    v2123 = v1034;
                    v2124 = 4294967295u;
                    v2125 = v1067;
                    _pc = 2111u;
                } else {
                    _pc = 1754u;
                }
            }
            if (_pc == 1754u) {
                uint v1755 = (v1035 >> 3u);
                uint v1756 = (v1745 << 13u);
                uint64_t v1757 = uint64_t(v1755);
                uint64_t v1758 = (v1757 << 6ull);
                uint v1759 = uint(v1758);
                uint64_t v1760 = (v1758 >> 32ull);
                uint v1761 = uint(v1760);
                v1762 = (1073741823u & v1700);
                uint v1763 = (v1756 & 4293918720u);
                v1764 = (v1763 | v1745);
                v1765 = (v1759 + v697);
                bool v1766 = (v1765 < v1759);
                bool v1767 = (v1751 && v1766);
                bool v1768 = (v1750 && v1767);
                uint v1769 = (v698 + v1761);
                uint v1770 = (v1768 ? 1u : 0u);
                v1771 = (v1769 + v1770);
                v1772 = (1073741823u != v1762);
                v1773 = (v1765 + 64u);
                bool v1774 = (v1773 < v1765);
                uint v1775 = (v1774 ? 1u : 0u);
                uint v1776 = (v1771 + v1775);
                uint v1777 = (v1773 >> 16u);
                uint v1778 = (v1776 & 255u);
                uint v1779 = (v1778 << 16u);
                uint v1780 = (v1777 | v1779);
                v1781 = min(v1780, 2097151u);
                uint v1782 = (v1781 << 3u);
                float4 v1783 = float4(asfloat(g_srv_t254.Load2(v1782)), 0.0f, 0.0f);
                float v1784 = v1783.x;
                float v1785 = v1783.y;
                uint v1786 = asuint(v1784);
                v1787 = asuint(v1785);
                v1788 = (v1786 & 2147483647u);
                bool v1789 = (v1788 == 0u);
                if (v1789) {
                    _pc = 1790u;
                } else {
                    _pc = 1794u;
                }
            }
            if (_pc == 1790u) {
                uint v1791 = (v1781 % 4095u);
                uint v1792 = (v1791 + 1u);
                uint v1793 = (v1792 << 2u);
                g_uav_u253.Store(v1793, v1781);
                _pc = 1794u;
            }
            if (_pc == 1794u) {
                uint v1795 = (v29 + v1788);
                v1796 = min(v1795, 2097151u);
                uint v1799 = (v1773 & 65535u);
                uint v1800 = (v1787 + v1799);
                float4 v1801 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1796)).Load3(v1800)), 0.0f);
                v1802 = v1801.x;
                v1803 = v1801.y;
                v1804 = v1801.z;
                bool v1805 = (v1751 && v1772);
                bool v1806 = (v1750 && v1805);
                v1807 = (v1806 ? v1762 : 4294967295u);
                bool v1808 = (int(4294967295u) < int(v1700));
                if (v1808) {
                    _pc = 1810u;
                } else {
                    v2066 = v1693;
                    v2067 = v1694;
                    v2068 = v1695;
                    v2069 = v1696;
                    v2070 = v1697;
                    v2071 = v1702;
                    v2072 = v1067;
                    _pc = 2065u;
                }
            }
            if (_pc == 1810u) {
                v1811 = (v1765 + 76u);
                bool v1812 = (v1811 < v1765);
                uint v1813 = (v1812 ? 1u : 0u);
                uint v1814 = (v1771 + v1813);
                uint v1815 = (v1811 >> 16u);
                uint v1816 = (v1814 & 255u);
                uint v1817 = (v1816 << 16u);
                uint v1818 = (v1815 | v1817);
                v1819 = min(v1818, 2097151u);
                uint v1820 = (v1819 << 3u);
                float4 v1821 = float4(asfloat(g_srv_t254.Load2(v1820)), 0.0f, 0.0f);
                float v1822 = v1821.x;
                float v1823 = v1821.y;
                uint v1824 = asuint(v1822);
                v1825 = asuint(v1823);
                v1826 = (v1824 & 2147483647u);
                bool v1827 = (v1826 == 0u);
                if (v1827) {
                    _pc = 1828u;
                } else {
                    _pc = 1832u;
                }
            }
            if (_pc == 1828u) {
                uint v1829 = (v1819 % 4095u);
                uint v1830 = (v1829 + 1u);
                uint v1831 = (v1830 << 2u);
                g_uav_u253.Store(v1831, v1819);
                _pc = 1832u;
            }
            if (_pc == 1832u) {
                uint v1833 = (v29 + v1826);
                v1834 = min(v1833, 2097151u);
                uint v1837 = (v1811 & 65535u);
                uint v1838 = (v1825 + v1837);
                float4 v1839 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1834)).Load(v1838)), 0.0f, 0.0f, 0.0f);
                v1840 = v1839.x;
                v1841 = (v1765 + 80u);
                bool v1842 = (v1841 < v1765);
                uint v1843 = (v1842 ? 1u : 0u);
                uint v1844 = (v1771 + v1843);
                uint v1845 = (v1841 >> 16u);
                uint v1846 = (v1844 & 255u);
                uint v1847 = (v1846 << 16u);
                uint v1848 = (v1845 | v1847);
                v1849 = min(v1848, 2097151u);
                uint v1850 = (v1849 << 3u);
                float4 v1851 = float4(asfloat(g_srv_t254.Load2(v1850)), 0.0f, 0.0f);
                float v1852 = v1851.x;
                float v1853 = v1851.y;
                uint v1854 = asuint(v1852);
                v1855 = asuint(v1853);
                v1856 = (v1854 & 2147483647u);
                bool v1857 = (v1856 == 0u);
                if (v1857) {
                    _pc = 1858u;
                } else {
                    _pc = 1862u;
                }
            }
            if (_pc == 1858u) {
                uint v1859 = (v1849 % 4095u);
                uint v1860 = (v1859 + 1u);
                uint v1861 = (v1860 << 2u);
                g_uav_u253.Store(v1861, v1849);
                _pc = 1862u;
            }
            if (_pc == 1862u) {
                uint v1863 = (v29 + v1856);
                v1864 = min(v1863, 2097151u);
                uint v1867 = (v1841 & 65535u);
                uint v1868 = (v1855 + v1867);
                float4 v1869 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1864)).Load2(v1868)), 0.0f, 0.0f);
                v1870 = v1869.x;
                v1871 = v1869.y;
                v1872 = (v1765 + 88u);
                bool v1873 = (v1872 < v1765);
                uint v1874 = (v1873 ? 1u : 0u);
                uint v1875 = (v1771 + v1874);
                uint v1876 = (v1872 >> 16u);
                uint v1877 = (v1875 & 255u);
                uint v1878 = (v1877 << 16u);
                uint v1879 = (v1876 | v1878);
                v1880 = min(v1879, 2097151u);
                uint v1881 = (v1880 << 3u);
                float4 v1882 = float4(asfloat(g_srv_t254.Load2(v1881)), 0.0f, 0.0f);
                float v1883 = v1882.x;
                float v1884 = v1882.y;
                uint v1885 = asuint(v1883);
                v1886 = asuint(v1884);
                v1887 = (v1885 & 2147483647u);
                bool v1888 = (v1887 == 0u);
                if (v1888) {
                    _pc = 1889u;
                } else {
                    _pc = 1893u;
                }
            }
            if (_pc == 1889u) {
                uint v1890 = (v1880 % 4095u);
                uint v1891 = (v1890 + 1u);
                uint v1892 = (v1891 << 2u);
                g_uav_u253.Store(v1892, v1880);
                _pc = 1893u;
            }
            if (_pc == 1893u) {
                uint v1894 = (v29 + v1887);
                v1895 = min(v1894, 2097151u);
                uint v1898 = (v1872 & 65535u);
                uint v1899 = (v1886 + v1898);
                float4 v1900 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1895)).Load(v1899)), 0.0f, 0.0f, 0.0f);
                v1901 = v1900.x;
                v1902 = (v1765 + 92u);
                bool v1903 = (v1902 < v1765);
                uint v1904 = (v1903 ? 1u : 0u);
                uint v1905 = (v1771 + v1904);
                uint v1906 = (v1902 >> 16u);
                uint v1907 = (v1905 & 255u);
                uint v1908 = (v1907 << 16u);
                uint v1909 = (v1906 | v1908);
                v1910 = min(v1909, 2097151u);
                uint v1911 = (v1910 << 3u);
                float4 v1912 = float4(asfloat(g_srv_t254.Load2(v1911)), 0.0f, 0.0f);
                float v1913 = v1912.x;
                float v1914 = v1912.y;
                uint v1915 = asuint(v1913);
                v1916 = asuint(v1914);
                v1917 = (v1915 & 2147483647u);
                bool v1918 = (v1917 == 0u);
                if (v1918) {
                    _pc = 1919u;
                } else {
                    _pc = 1923u;
                }
            }
            if (_pc == 1919u) {
                uint v1920 = (v1910 % 4095u);
                uint v1921 = (v1920 + 1u);
                uint v1922 = (v1921 << 2u);
                g_uav_u253.Store(v1922, v1910);
                _pc = 1923u;
            }
            if (_pc == 1923u) {
                uint v1924 = (v29 + v1917);
                v1925 = min(v1924, 2097151u);
                uint v1928 = (v1902 & 65535u);
                uint v1929 = (v1916 + v1928);
                float4 v1930 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1925)).Load2(v1929)), 0.0f, 0.0f);
                v1931 = v1930.x;
                v1932 = asuint(v1931);
                v1933 = v1930.y;
                v1934 = (v1765 + 100u);
                bool v1935 = (v1934 < v1765);
                uint v1936 = (v1935 ? 1u : 0u);
                uint v1937 = (v1771 + v1936);
                uint v1938 = (v1934 >> 16u);
                uint v1939 = (v1937 & 255u);
                uint v1940 = (v1939 << 16u);
                uint v1941 = (v1938 | v1940);
                v1942 = min(v1941, 2097151u);
                uint v1943 = (v1942 << 3u);
                float4 v1944 = float4(asfloat(g_srv_t254.Load2(v1943)), 0.0f, 0.0f);
                float v1945 = v1944.x;
                float v1946 = v1944.y;
                uint v1947 = asuint(v1945);
                v1948 = asuint(v1946);
                v1949 = (v1947 & 2147483647u);
                bool v1950 = (v1949 == 0u);
                if (v1950) {
                    _pc = 1951u;
                } else {
                    _pc = 1955u;
                }
            }
            if (_pc == 1951u) {
                uint v1952 = (v1942 % 4095u);
                uint v1953 = (v1952 + 1u);
                uint v1954 = (v1953 << 2u);
                g_uav_u253.Store(v1954, v1942);
                _pc = 1955u;
            }
            if (_pc == 1955u) {
                uint v1956 = (v29 + v1949);
                v1957 = min(v1956, 2097151u);
                uint v1960 = (v1934 & 65535u);
                uint v1961 = (v1948 + v1960);
                float4 v1962 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1957)).Load(v1961)), 0.0f, 0.0f, 0.0f);
                v1963 = v1962.x;
                v1964 = (v1765 + 104u);
                bool v1965 = (v1964 < v1765);
                uint v1966 = (v1965 ? 1u : 0u);
                uint v1967 = (v1771 + v1966);
                uint v1968 = (v1964 >> 16u);
                uint v1969 = (v1967 & 255u);
                uint v1970 = (v1969 << 16u);
                uint v1971 = (v1968 | v1970);
                v1972 = min(v1971, 2097151u);
                uint v1973 = (v1972 << 3u);
                float4 v1974 = float4(asfloat(g_srv_t254.Load2(v1973)), 0.0f, 0.0f);
                float v1975 = v1974.x;
                float v1976 = v1974.y;
                uint v1977 = asuint(v1975);
                v1978 = asuint(v1976);
                v1979 = (v1977 & 2147483647u);
                bool v1980 = (v1979 == 0u);
                if (v1980) {
                    _pc = 1981u;
                } else {
                    _pc = 1985u;
                }
            }
            if (_pc == 1981u) {
                uint v1982 = (v1972 % 4095u);
                uint v1983 = (v1982 + 1u);
                uint v1984 = (v1983 << 2u);
                g_uav_u253.Store(v1984, v1972);
                _pc = 1985u;
            }
            if (_pc == 1985u) {
                uint v1986 = (v29 + v1979);
                v1987 = min(v1986, 2097151u);
                uint v1990 = (v1964 & 65535u);
                uint v1991 = (v1978 + v1990);
                float4 v1992 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v1987)).Load(v1991)), 0.0f, 0.0f, 0.0f);
                v1993 = v1992.x;
                v1994 = (v1765 + 108u);
                bool v1995 = (v1994 < v1765);
                uint v1996 = (v1995 ? 1u : 0u);
                uint v1997 = (v1771 + v1996);
                uint v1998 = (v1994 >> 16u);
                uint v1999 = (v1997 & 255u);
                uint v2000 = (v1999 << 16u);
                uint v2001 = (v1998 | v2000);
                v2002 = min(v2001, 2097151u);
                uint v2003 = (v2002 << 3u);
                float4 v2004 = float4(asfloat(g_srv_t254.Load2(v2003)), 0.0f, 0.0f);
                float v2005 = v2004.x;
                float v2006 = v2004.y;
                uint v2007 = asuint(v2005);
                v2008 = asuint(v2006);
                v2009 = (v2007 & 2147483647u);
                bool v2010 = (v2009 == 0u);
                if (v2010) {
                    _pc = 2011u;
                } else {
                    _pc = 2015u;
                }
            }
            if (_pc == 2011u) {
                uint v2012 = (v2002 % 4095u);
                uint v2013 = (v2012 + 1u);
                uint v2014 = (v2013 << 2u);
                g_uav_u253.Store(v2014, v2002);
                _pc = 2015u;
            }
            if (_pc == 2015u) {
                uint v2016 = (v29 + v2009);
                v2017 = min(v2016, 2097151u);
                uint v2020 = (v1994 & 65535u);
                uint v2021 = (v2008 + v2020);
                float4 v2022 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2017)).Load(v2021)), 0.0f, 0.0f, 0.0f);
                float v2023 = v2022.x;
                float v2024 = (v1840 * v737);
                float v2029 = (v1840 * v233);
                float v2033 = (v1901 * v737);
                float v2037 = (v1901 * v233);
                float v2040 = (v1963 * v737);
                float v2044 = (v1963 * v233);
                float v2047 = mad(v1870, v739, v2024);
                float v2048 = mad(v1931, v739, v2033);
                float v2049 = mad(v1870, v245, v2029);
                float v2050 = mad(v1931, v245, v2037);
                float v2051 = mad(v1993, v739, v2040);
                float v2052 = mad(v1993, v245, v2044);
                float v2053 = mad(v1871, v735, v2047);
                v2054 = asuint(v2053);
                float v2055 = mad(v1933, v735, v2048);
                v2056 = asuint(v2055);
                float v2057 = mad(v1871, v253, v2049);
                v2058 = asuint(v2057);
                float v2059 = mad(v2023, v735, v2051);
                v2060 = asuint(v2059);
                float v2061 = mad(v1933, v253, v2050);
                v2062 = asuint(v2061);
                float v2063 = mad(v2023, v253, v2052);
                v2064 = asuint(v2063);
                v2066 = v2058;
                v2067 = v2062;
                v2068 = v2054;
                v2069 = v2056;
                v2070 = v2064;
                v2071 = v2060;
                v2072 = v1932;
                _pc = 2065u;
            }
            if (_pc == 2065u) {
                uint v2073 = (v1699 >> 24u);
                float v2074 = asfloat(v2068);
                float v2075 = (v2074 + v1802);
                v2076 = asuint(v2075);
                float v2077 = asfloat(v2069);
                float v2078 = (v2077 + v1803);
                v2079 = asuint(v2078);
                float v2080 = asfloat(v2071);
                float v2081 = (v2080 + v1804);
                v2082 = asuint(v2081);
                uint v2083 = (2u & v2073);
                uint v2084 = (4294967293u & v768);
                uint v2085 = (v2083 | v2084);
                uint v2086 = (v2073 ^ 1u);
                uint v2087 = (v2086 & 3u);
                uint v2088 = (v2087 << 30u);
                uint v2089 = uint(int(v2088) >> int(30u));
                uint v2090 = (1u & v2089);
                uint v2091 = (v2089 << 8u);
                uint v2092 = uint(int(v2091) >> int(8u));
                uint v2093 = (v2090 << 8u);
                uint v2094 = uint(int(v2093) >> int(8u));
                uint v2095 = (v2092 * v2094);
                uint v2096 = (12u & v2073);
                uint v2097 = (v2095 << 8u);
                uint v2098 = uint(int(v2097) >> int(8u));
                uint v2099 = (v2098 & 3u);
                uint v2100 = (v2099 | v2096);
                uint v2101 = (v2100 << 2u);
                uint v2102 = (60u & v2101);
                uint v2103 = (4294967235u & v2085);
                uint v2104 = (v2102 | v2103);
                uint v2105 = (v1699 << 7u);
                uint v2106 = (2147483520u & v2105);
                uint v2107 = (4294967168u & v2106);
                uint v2108 = (127u & v2104);
                v2109 = (v2107 | v2108);
                v2112 = v1764;
                v2113 = v2066;
                v2114 = v2067;
                v2115 = v2076;
                v2116 = v2109;
                v2117 = v2079;
                v2118 = v2070;
                v2119 = v2082;
                v2120 = v1807;
                v2121 = v1701;
                v2122 = v1628;
                v2123 = 0u;
                v2124 = v1807;
                v2125 = v2072;
                _pc = 2111u;
            }
            if (_pc == 2111u) {
                v2127 = v2112;
                v2128 = v2113;
                v2129 = v2114;
                v2130 = v2115;
                v2131 = v2116;
                v2132 = v2117;
                v2133 = v2118;
                v2134 = v2119;
                v2135 = v2120;
                v2136 = v2121;
                v2137 = v2123;
                v2138 = v2124;
                v2139 = v2122;
                v2140 = v2125;
                _pc = 2126u;
            }
            if (_pc == 2126u) {
                bool v2141 = (4u > v2139);
                if (v2141) {
                    _pc = 2143u;
                } else {
                    v2419 = v754;
                    v2420 = v756;
                    v2421 = v759;
                    v2422 = v761;
                    v2423 = v762;
                    v2424 = v763;
                    v2425 = v764;
                    v2426 = v765;
                    v2427 = v2138;
                    v2428 = v2140;
                    _pc = 2418u;
                }
            }
            if (_pc == 2143u) {
                bool v2144 = (0u == v2139);
                float v2145 = asfloat(v1625);
                v2146 = (1.0f / v2145);
                uint v2147 = (v1698 >> 7u);
                uint v2148 = uint(int(v2131) >> int(2u));
                uint v2149 = (v2148 & 3u);
                uint v2150 = (v2149 << 30u);
                uint v2151 = uint(int(v2150) >> int(30u));
                uint v2152 = (v2144 ? 1u : 0u);
                uint v2153 = uint(int(v1625) >> int(16u));
                uint v2154 = (v2153 << 8u);
                uint v2155 = uint(int(v2154) >> int(8u));
                uint v2156 = (v2151 << 8u);
                uint v2157 = uint(int(v2156) >> int(8u));
                v2158 = (v2155 * v2157);
                uint v2159 = (v2152 & v2147);
                float v2160 = asfloat(v1624);
                v2161 = (v2146 * v2160);
                v2166 = asuint(v2161);
                bool v2167 = (int(0u) > int(v2158));
                bool v2168 = (0u != v2159);
                bool v2169 = (0.0f > v2161);
                uint v2170 = (v2168 ? 1u : 4294967295u);
                bool v2171 = (v2161 >= v1074);
                v2172 = (v2170 | v2138);
                bool v2173 = (v2169 || v2171);
                bool v2174 = (v2167 || v2173);
                if (v2174) {
                    v2419 = v754;
                    v2420 = v756;
                    v2421 = v759;
                    v2422 = v761;
                    v2423 = v762;
                    v2424 = v763;
                    v2425 = v764;
                    v2426 = v765;
                    v2427 = v2172;
                    v2428 = v2158;
                    _pc = 2418u;
                } else {
                    _pc = 2175u;
                }
            }
            if (_pc == 2175u) {
                uint v2176 = (v2131 >> 4u);
                uint v2177 = (v2176 & 3u);
                float v2178 = asfloat(v1627);
                float v2179 = (v2146 * v2178);
                v2183 = asuint(v2179);
                bool v2184 = (0.0f < v2146);
                uint v2185 = (v2131 >> 1u);
                uint v2186 = (v2185 & 1u);
                uint v2187 = (v1698 & 1u);
                uint v2188 = (v2187 | v2177);
                float v2189 = asfloat(v1626);
                float v2190 = (v2146 * v2189);
                v2194 = asuint(v2190);
                uint v2195 = (v2184 ? 254u : 255u);
                v2196 = (v2186 ^ v2195);
                bool v2197 = (1u != v2188);
                if (v2197) {
                    _pc = 2199u;
                } else {
                    v2409 = v756;
                    v2410 = v759;
                    v2411 = v2166;
                    v2412 = v2194;
                    v2413 = v2183;
                    v2414 = v2196;
                    v2415 = v1692;
                    v2416 = v1691;
                    _pc = 2408u;
                }
            }
            if (_pc == 2199u) {
                uint v2200 = (v1692 >> 3u);
                v2201 = (0u != v1691);
                uint64_t v2202 = uint64_t(v2200);
                uint64_t v2203 = (v2202 << 6ull);
                uint v2204 = uint(v2203);
                uint64_t v2205 = (v2203 >> 32ull);
                uint v2206 = uint(v2205);
                v2207 = (v2204 + v697);
                bool v2208 = (v2207 < v2204);
                uint v2209 = (v698 + v2206);
                uint v2210 = (v2208 ? 1u : 0u);
                uint v2211 = (v2209 + v2210);
                v2212 = (0u != v1692);
                v2213 = (52u | v2207);
                uint v2214 = (v2213 >> 16u);
                uint v2215 = (v2211 & 255u);
                v2216 = (v2215 << 16u);
                uint v2217 = (v2214 | v2216);
                v2218 = min(v2217, 2097151u);
                uint v2219 = (v2218 << 3u);
                float4 v2220 = float4(asfloat(g_srv_t254.Load2(v2219)), 0.0f, 0.0f);
                float v2221 = v2220.x;
                float v2222 = v2220.y;
                uint v2223 = asuint(v2221);
                v2224 = asuint(v2222);
                v2225 = (v2223 & 2147483647u);
                bool v2226 = (v2225 == 0u);
                if (v2226) {
                    _pc = 2227u;
                } else {
                    _pc = 2231u;
                }
            }
            if (_pc == 2227u) {
                uint v2228 = (v2218 % 4095u);
                uint v2229 = (v2228 + 1u);
                uint v2230 = (v2229 << 2u);
                g_uav_u253.Store(v2230, v2218);
                _pc = 2231u;
            }
            if (_pc == 2231u) {
                uint v2232 = (v29 + v2225);
                v2233 = min(v2232, 2097151u);
                uint v2236 = (v2213 & 65535u);
                uint v2237 = (v2224 + v2236);
                float4 v2238 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2233)).Load(v2237)), 0.0f, 0.0f, 0.0f);
                float v2239 = v2238.x;
                uint v2240 = asuint(v2239);
                v2241 = (16777215u & v2240);
                bool v2242 = (v2212 != true);
                bool v2243 = (v2201 ? v2242 : true);
                if (v2243) {
                    v2320 = 0u;
                    _pc = 2319u;
                } else {
                    _pc = 2244u;
                }
            }
            if (_pc == 2244u) {
                v2245 = (60u | v2207);
                v2246 = (v1691 >> 3u);
                uint v2247 = (v2245 >> 16u);
                uint v2248 = (v2247 | v2216);
                v2249 = min(v2248, 2097151u);
                uint v2250 = (v2249 << 3u);
                float4 v2251 = float4(asfloat(g_srv_t254.Load2(v2250)), 0.0f, 0.0f);
                float v2252 = v2251.x;
                float v2253 = v2251.y;
                uint v2254 = asuint(v2252);
                v2255 = asuint(v2253);
                v2256 = (v2254 & 2147483647u);
                bool v2257 = (v2256 == 0u);
                if (v2257) {
                    _pc = 2258u;
                } else {
                    _pc = 2262u;
                }
            }
            if (_pc == 2258u) {
                uint v2259 = (v2249 % 4095u);
                uint v2260 = (v2259 + 1u);
                uint v2261 = (v2260 << 2u);
                g_uav_u253.Store(v2261, v2249);
                _pc = 2262u;
            }
            if (_pc == 2262u) {
                uint v2263 = (v29 + v2256);
                v2264 = min(v2263, 2097151u);
                uint v2267 = (v2245 & 65535u);
                uint v2268 = (v2255 + v2267);
                float4 v2269 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2264)).Load(v2268)), 0.0f, 0.0f, 0.0f);
                float v2270 = v2269.x;
                uint v2271 = asuint(v2270);
                uint64_t v2272 = uint64_t(v2246);
                uint64_t v2273 = (v2272 << 6ull);
                uint v2274 = uint(v2273);
                uint64_t v2275 = (v2273 >> 32ull);
                uint v2276 = uint(v2275);
                uint64_t v2277 = uint64_t(v2271);
                uint64_t v2278 = (v2277 << 8ull);
                uint v2279 = uint(v2278);
                uint64_t v2280 = (v2278 >> 32ull);
                uint v2281 = uint(v2280);
                uint v2282 = (v2279 + v2274);
                bool v2283 = (v2282 < v2279);
                bool v2284 = (v2212 && v2283);
                bool v2285 = (v2201 && v2284);
                uint v2286 = (v2281 + v2276);
                uint v2287 = (v2285 ? 1u : 0u);
                uint v2288 = (v2286 + v2287);
                v2289 = (48u | v2282);
                uint v2290 = (v2289 >> 16u);
                uint v2291 = (v2288 & 255u);
                uint v2292 = (v2291 << 16u);
                uint v2293 = (v2290 | v2292);
                v2294 = min(v2293, 2097151u);
                uint v2295 = (v2294 << 3u);
                float4 v2296 = float4(asfloat(g_srv_t254.Load2(v2295)), 0.0f, 0.0f);
                float v2297 = v2296.x;
                float v2298 = v2296.y;
                uint v2299 = asuint(v2297);
                v2300 = asuint(v2298);
                v2301 = (v2299 & 2147483647u);
                bool v2302 = (v2301 == 0u);
                if (v2302) {
                    _pc = 2303u;
                } else {
                    _pc = 2307u;
                }
            }
            if (_pc == 2303u) {
                uint v2304 = (v2294 % 4095u);
                uint v2305 = (v2304 + 1u);
                uint v2306 = (v2305 << 2u);
                g_uav_u253.Store(v2306, v2294);
                _pc = 2307u;
            }
            if (_pc == 2307u) {
                uint v2308 = (v29 + v2301);
                v2309 = min(v2308, 2097151u);
                uint v2312 = (v2289 & 65535u);
                uint v2313 = (v2300 + v2312);
                float4 v2314 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2309)).Load(v2313)), 0.0f, 0.0f, 0.0f);
                float v2315 = v2314.x;
                uint v2316 = asuint(v2315);
                v2317 = (v2316 >> 8u);
                v2320 = v2317;
                _pc = 2319u;
            }
            if (_pc == 2319u) {
                uint v2321 = (v2320 + v2241);
                uint v2322 = (v2321 * 116u);
                float4 v2326 = float4(asfloat(heap_bab(v2323).Load(v2322)), 0.0f, 0.0f, 0.0f);
                float v2327 = v2326.x;
                v2328 = asuint(v2327);
                v2329 = (4096u & v2328);
                bool v2330 = (0u == v2329);
                if (v2330) {
                    _pc = 2332u;
                } else {
                    v2398 = v756;
                    v2399 = v759;
                    v2400 = 0u;
                    _pc = 2397u;
                }
            }
            if (_pc == 2332u) {
                v2333 = (2048u & v2328);
                v2334 = (0u == v2333);
                if (v2334) {
                    _pc = 2336u;
                } else {
                    v2392 = v756;
                    v2393 = v759;
                    v2394 = v2333;
                    _pc = 2391u;
                }
            }
            if (_pc == 2336u) {
                v2337 = (245760u & v2328);
                v2338 = (0u == v2337);
                if (v2338) {
                    _pc = 2340u;
                } else {
                    v2382 = v2328;
                    v2383 = v2337;
                    v2384 = v2329;
                    _pc = 2381u;
                }
            }
            if (_pc == 2340u) {
                uint v2341 = (v2328 >> 9u);
                float v2342 = asfloat(v756);
                bool v2343 = (v2161 < v2342);
                uint v2344 = (1u & v2341);
                bool v2345 = (1u == v2344);
                v2346 = (v2345 != true);
                bool v2347 = (v2343 ? v2346 : true);
                if (v2347) {
                    v2378 = v756;
                    v2379 = v759;
                    _pc = 2377u;
                } else {
                    _pc = 2348u;
                }
            }
            if (_pc == 2348u) {
                v2349 = (48u | v2207);
                uint v2350 = (v2349 >> 16u);
                uint v2351 = (v2350 | v2216);
                v2352 = min(v2351, 2097151u);
                uint v2353 = (v2352 << 3u);
                float4 v2354 = float4(asfloat(g_srv_t254.Load2(v2353)), 0.0f, 0.0f);
                float v2355 = v2354.x;
                float v2356 = v2354.y;
                uint v2357 = asuint(v2355);
                v2358 = asuint(v2356);
                v2359 = (v2357 & 2147483647u);
                bool v2360 = (v2359 == 0u);
                if (v2360) {
                    _pc = 2361u;
                } else {
                    _pc = 2365u;
                }
            }
            if (_pc == 2361u) {
                uint v2362 = (v2352 % 4095u);
                uint v2363 = (v2362 + 1u);
                uint v2364 = (v2363 << 2u);
                g_uav_u253.Store(v2364, v2352);
                _pc = 2365u;
            }
            if (_pc == 2365u) {
                uint v2366 = (v29 + v2359);
                v2367 = min(v2366, 2097151u);
                uint v2370 = (v2349 & 65535u);
                uint v2371 = (v2358 + v2370);
                float4 v2372 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2367)).Load(v2371)), 0.0f, 0.0f, 0.0f);
                float v2373 = v2372.x;
                uint v2374 = asuint(v2373);
                v2375 = (1023u & v2374);
                v2378 = v2166;
                v2379 = v2375;
                _pc = 2377u;
            }
            if (_pc == 2377u) {
                v2380 = (v2346 ? 4294967295u : 0u);
                v2382 = v2378;
                v2383 = v2380;
                v2384 = v2379;
                _pc = 2381u;
            }
            if (_pc == 2381u) {
                if (v2338) {
                    _pc = 2386u;
                } else {
                    v2388 = v756;
                    v2389 = 0u;
                    v2390 = v759;
                    _pc = 2387u;
                }
            }
            if (_pc == 2386u) {
                v2388 = v2382;
                v2389 = v2383;
                v2390 = v2384;
                _pc = 2387u;
            }
            if (_pc == 2387u) {
                v2392 = v2388;
                v2393 = v2390;
                v2394 = v2389;
                _pc = 2391u;
            }
            if (_pc == 2391u) {
                bool v2395 = (v2334 != true);
                v2396 = (v2395 ? 0u : v2394);
                v2398 = v2392;
                v2399 = v2393;
                v2400 = v2396;
                _pc = 2397u;
            }
            if (_pc == 2397u) {
                bool v2401 = (4294967295u == v2400);
                v2402 = (v2401 ? v2183 : v761);
                v2403 = (v2401 ? v2194 : v754);
                v2404 = (v2401 ? v1692 : v765);
                v2405 = (v2401 ? v1691 : v764);
                v2406 = (v2401 ? v2196 : v763);
                v2407 = (v2401 ? v2166 : v762);
                v2409 = v2398;
                v2410 = v2399;
                v2411 = v2407;
                v2412 = v2403;
                v2413 = v2402;
                v2414 = v2406;
                v2415 = v2404;
                v2416 = v2405;
                _pc = 2408u;
            }
            if (_pc == 2408u) {
                v2419 = v2412;
                v2420 = v2409;
                v2421 = v2410;
                v2422 = v2413;
                v2423 = v2411;
                v2424 = v2414;
                v2425 = v2416;
                v2426 = v2415;
                v2427 = v2172;
                v2428 = v2415;
                _pc = 2418u;
            }
            if (_pc == 2418u) {
                uint v2429 = (14u & v2139);
                bool v2430 = (4u == v2429);
                if (v2430) {
                    _pc = 2432u;
                } else {
                    v2507 = v2135;
                    v2508 = v2427;
                    v2509 = v1624;
                    v2510 = 4294967295u;
                    v2511 = 4294967295u;
                    v2512 = 4294967295u;
                    _pc = 2506u;
                }
            }
            if (_pc == 2432u) {
                uint v2433 = (v1625 & 4u);
                uint v2434 = (v2433 | 1u);
                uint v2435 = (v1626 & 4u);
                uint v2436 = (v2435 | 2u);
                uint v2437 = (v1627 << 29u);
                uint v2438 = (v1624 << 29u);
                uint v2439 = (v2434 << 29u);
                uint v2440 = (v2439 | v1625);
                uint v2441 = (v2436 << 29u);
                uint v2442 = (v2441 | v1626);
                uint v2443 = (v1627 | v2437);
                uint v2444 = (v2443 | 1610612736u);
                uint v2445 = (v2438 & 2147483648u);
                uint v2446 = (v2445 | v1624);
                bool v2447 = (v2440 < v2442);
                uint v2448 = (v2447 ? v2440 : v2442);
                bool v2449 = (v2448 < v2444);
                uint v2450 = (v2449 ? v2448 : v2444);
                bool v2451 = (v2440 > v2442);
                uint v2452 = (v2451 ? v2440 : v2442);
                bool v2453 = (v2452 < v2444);
                uint v2454 = (v2453 ? v2452 : v2444);
                bool v2455 = (v2448 > v2454);
                v2456 = (v2455 ? v2448 : v2454);
                bool v2457 = (v2452 > v2444);
                v2458 = (v2457 ? v2452 : v2444);
                bool v2459 = (v2446 < v2450);
                v2460 = (v2459 ? v2446 : v2450);
                bool v2461 = (v2446 > v2450);
                v2462 = (v2461 ? v2446 : v2450);
                bool v2463 = (v2135 != v2427);
                if (v2463) {
                    _pc = 2465u;
                } else {
                    v2497 = v2460;
                    v2498 = v2458;
                    v2499 = v2456;
                    v2500 = v2462;
                    _pc = 2496u;
                }
            }
            if (_pc == 2465u) {
                bool v2466 = (v2462 < v2456);
                uint v2467 = (v2466 ? v2462 : v2456);
                bool v2468 = (v2462 > v2456);
                uint v2469 = (v2468 ? v2462 : v2456);
                bool v2470 = (v2469 < v2458);
                uint v2471 = (v2470 ? v2469 : v2458);
                bool v2472 = (v2467 > v2471);
                uint v2473 = (v2472 ? v2467 : v2471);
                bool v2474 = (v2467 < v2458);
                uint v2475 = (v2474 ? v2467 : v2458);
                bool v2476 = (v2469 > v2458);
                uint v2477 = (v2476 ? v2469 : v2458);
                uint v2478 = (v2460 & 536870911u);
                uint v2479 = (v2478 << 3u);
                uint v2480 = uint(int(v2479) >> int(3u));
                uint v2481 = (v2473 & 536870911u);
                uint v2482 = (v2481 << 3u);
                uint v2483 = uint(int(v2482) >> int(3u));
                uint v2484 = (v2475 & 536870911u);
                uint v2485 = (v2484 << 3u);
                uint v2486 = uint(int(v2485) >> int(3u));
                bool v2487 = (v2483 == v2135);
                bool v2488 = (v2486 == v2135);
                uint v2489 = (v2487 ? v2477 : 4294967295u);
                bool v2490 = (v2480 == v2135);
                uint v2491 = (v2488 ? v2473 : v2489);
                v2492 = (v2490 ? v2473 : 4294967295u);
                bool v2493 = (v2488 || v2490);
                v2494 = (v2493 ? v2477 : 4294967295u);
                v2495 = (v2490 ? v2475 : v2491);
                v2497 = v2495;
                v2498 = 4294967295u;
                v2499 = v2492;
                v2500 = v2494;
                _pc = 2496u;
            }
            if (_pc == 2496u) {
                uint v2501 = (v2497 & 536870911u);
                uint v2502 = (v2501 << 3u);
                v2503 = uint(int(v2502) >> int(3u));
                bool v2504 = (int(4294967295u) > int(v2497));
                v2505 = (v2504 ? v2503 : v2427);
                v2507 = v2505;
                v2508 = v2503;
                v2509 = v2503;
                v2510 = v2498;
                v2511 = v2499;
                v2512 = v2500;
                _pc = 2506u;
            }
            if (_pc == 2506u) {
                v2514 = v2419;
                v2515 = v1691;
                v2516 = v2420;
                v2517 = v1692;
                v2518 = v2127;
                v2519 = v2421;
                v2520 = v2128;
                v2521 = v2422;
                v2522 = v2423;
                v2523 = v2424;
                v2524 = v2425;
                v2525 = v2426;
                v2526 = v2129;
                v2527 = v2130;
                v2528 = v2131;
                v2529 = v2132;
                v2530 = v2133;
                v2531 = v1698;
                v2532 = v1699;
                v2533 = v1700;
                v2534 = v1701;
                v2535 = v2134;
                v2536 = v2507;
                v2537 = v2136;
                v2538 = 3u;
                v2539 = v2137;
                v2540 = v2508;
                v2541 = v2509;
                v2542 = v2510;
                v2543 = v2511;
                v2544 = v2512;
                v2545 = v2428;
                _pc = 2513u;
            }
            if (_pc == 2513u) {
                bool v2546 = (3u != v2538);
                if (v2546) {
                    _pc = 2550u; break;
                } else {
                    _pc = 2547u;
                }
            }
            if (_pc == 2547u) {
                v2548 = (v752 + 1u);
                bool v2549 = (v2548 < 4096u);
                if (v2549) {
                    v752 = v2548;
                    v753 = v1037;
                    v754 = v2514;
                    v755 = v2515;
                    v756 = v2516;
                    v757 = v2517;
                    v758 = v2518;
                    v759 = v2519;
                    v760 = v2520;
                    v761 = v2521;
                    v762 = v2522;
                    v763 = v2523;
                    v764 = v2524;
                    v765 = v2525;
                    v766 = v2526;
                    v767 = v2527;
                    v768 = v2528;
                    v769 = v2529;
                    v770 = v2530;
                    v771 = v2531;
                    v772 = v2532;
                    v773 = v2533;
                    v774 = v2534;
                    v775 = v2535;
                    v776 = v2536;
                    v777 = v2537;
                    v778 = v2539;
                    v779 = v2540;
                    v780 = v2541;
                    v781 = v2542;
                    v782 = v2543;
                    v783 = v2544;
                    v784 = v2545;
                    _pc = 751u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
    if (_pc == 2550u) {
        float v2551 = asfloat(v2516);
        v2552 = asfloat(v2522);
        bool v2553 = (v2551 <= v2552);
        uint v2554 = (4u & v2524);
        v2555 = (v2553 ? v2519 : 31u);
        bool v2556 = (4u > v2554);
        v2557 = (4294967295u == v1043);
        uint v2558 = (v2556 ? 1u : 2u);
        v2559 = (0u != v2524);
        uint v2560 = (v2559 ? v2558 : 0u);
        v2561 = (0u != v2560);
        bool v2562 = (v2561 != true);
        bool v2563 = (v2557 ? false : v2562);
        if (v2563) {
            v2934 = v2555;
            v2935 = 4294967295u;
            v2936 = 4294967295u;
            v2937 = 0u;
            v2938 = 0u;
            v2939 = 4294967295u;
            v2940 = 3212836864u;
            v2941 = 0u;
            v2942 = 0u;
            v2943 = v2522;
            v2944 = v2532;
            v2945 = 4294967295u;
            v2946 = v2534;
            v2947 = v2535;
            v2948 = v2536;
            v2949 = v2537;
            v2950 = v2538;
            v2951 = v2542;
            v2952 = v2544;
            v2953 = v2545;
            _pc = 2933u;
        } else {
            _pc = 2564u;
        }
    }
    if (_pc == 2564u) {
        uint v2565 = (v2525 >> 3u);
        uint64_t v2566 = uint64_t(v2565);
        uint64_t v2567 = (v2566 << 6ull);
        v2568 = uint(v2567);
        uint64_t v2569 = (v2567 >> 32ull);
        uint v2570 = uint(v2569);
        v2571 = (v2568 + v697);
        bool v2572 = (v2571 < v2568);
        bool v2573 = (v2561 && v2572);
        bool v2574 = (v2557 ? v2572 : v2573);
        v2575 = (v698 + v2570);
        uint v2576 = (v2574 ? 1u : 0u);
        uint v2577 = (v2575 + v2576);
        v2578 = (0u != v2525);
        v2579 = (52u | v2571);
        uint v2580 = (v2579 >> 16u);
        uint v2581 = (v2577 & 255u);
        v2582 = (v2581 << 16u);
        uint v2583 = (v2580 | v2582);
        v2584 = min(v2583, 2097151u);
        uint v2585 = (v2584 << 3u);
        float4 v2586 = float4(asfloat(g_srv_t254.Load2(v2585)), 0.0f, 0.0f);
        float v2587 = v2586.x;
        float v2588 = v2586.y;
        uint v2589 = asuint(v2587);
        v2590 = asuint(v2588);
        v2591 = (v2589 & 2147483647u);
        bool v2592 = (v2591 == 0u);
        if (v2592) {
            _pc = 2593u;
        } else {
            _pc = 2597u;
        }
    }
    if (_pc == 2593u) {
        uint v2594 = (v2584 % 4095u);
        uint v2595 = (v2594 + 1u);
        uint v2596 = (v2595 << 2u);
        g_uav_u253.Store(v2596, v2584);
        _pc = 2597u;
    }
    if (_pc == 2597u) {
        uint v2598 = (v29 + v2591);
        v2599 = min(v2598, 2097151u);
        uint v2602 = (v2579 & 65535u);
        uint v2603 = (v2590 + v2602);
        float4 v2604 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2599)).Load(v2603)), 0.0f, 0.0f, 0.0f);
        float v2605 = v2604.x;
        uint v2606 = asuint(v2605);
        v2607 = (16777215u & v2606);
        bool v2608 = (v2578 != true);
        bool v2609 = (v2559 ? v2608 : true);
        bool v2610 = (v2561 ? v2609 : true);
        v2611 = (v2557 ? v2609 : v2610);
        if (v2611) {
            v2690 = 0u;
            _pc = 2689u;
        } else {
            _pc = 2612u;
        }
    }
    if (_pc == 2612u) {
        v2613 = (60u | v2571);
        v2614 = (v2524 >> 3u);
        uint v2615 = (v2613 >> 16u);
        uint v2616 = (v2615 | v2582);
        v2617 = min(v2616, 2097151u);
        uint v2618 = (v2617 << 3u);
        float4 v2619 = float4(asfloat(g_srv_t254.Load2(v2618)), 0.0f, 0.0f);
        float v2620 = v2619.x;
        float v2621 = v2619.y;
        uint v2622 = asuint(v2620);
        v2623 = asuint(v2621);
        v2624 = (v2622 & 2147483647u);
        bool v2625 = (v2624 == 0u);
        if (v2625) {
            _pc = 2626u;
        } else {
            _pc = 2630u;
        }
    }
    if (_pc == 2626u) {
        uint v2627 = (v2617 % 4095u);
        uint v2628 = (v2627 + 1u);
        uint v2629 = (v2628 << 2u);
        g_uav_u253.Store(v2629, v2617);
        _pc = 2630u;
    }
    if (_pc == 2630u) {
        uint v2631 = (v29 + v2624);
        v2632 = min(v2631, 2097151u);
        uint v2635 = (v2613 & 65535u);
        uint v2636 = (v2623 + v2635);
        float4 v2637 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2632)).Load(v2636)), 0.0f, 0.0f, 0.0f);
        float v2638 = v2637.x;
        uint v2639 = asuint(v2638);
        uint64_t v2640 = uint64_t(v2614);
        uint64_t v2641 = (v2640 << 6ull);
        uint v2642 = uint(v2641);
        uint64_t v2643 = (v2641 >> 32ull);
        uint v2644 = uint(v2643);
        uint64_t v2645 = uint64_t(v2639);
        uint64_t v2646 = (v2645 << 8ull);
        uint v2647 = uint(v2646);
        uint64_t v2648 = (v2646 >> 32ull);
        uint v2649 = uint(v2648);
        uint v2650 = (v2647 + v2642);
        bool v2651 = (v2650 < v2647);
        bool v2652 = (v2578 && v2651);
        bool v2653 = (v2559 && v2652);
        bool v2654 = (v2561 && v2653);
        bool v2655 = (v2557 ? v2653 : v2654);
        uint v2656 = (v2649 + v2644);
        uint v2657 = (v2655 ? 1u : 0u);
        uint v2658 = (v2656 + v2657);
        v2659 = (48u | v2650);
        uint v2660 = (v2659 >> 16u);
        uint v2661 = (v2658 & 255u);
        uint v2662 = (v2661 << 16u);
        uint v2663 = (v2660 | v2662);
        v2664 = min(v2663, 2097151u);
        uint v2665 = (v2664 << 3u);
        float4 v2666 = float4(asfloat(g_srv_t254.Load2(v2665)), 0.0f, 0.0f);
        float v2667 = v2666.x;
        float v2668 = v2666.y;
        uint v2669 = asuint(v2667);
        v2670 = asuint(v2668);
        v2671 = (v2669 & 2147483647u);
        bool v2672 = (v2671 == 0u);
        if (v2672) {
            _pc = 2673u;
        } else {
            _pc = 2677u;
        }
    }
    if (_pc == 2673u) {
        uint v2674 = (v2664 % 4095u);
        uint v2675 = (v2674 + 1u);
        uint v2676 = (v2675 << 2u);
        g_uav_u253.Store(v2676, v2664);
        _pc = 2677u;
    }
    if (_pc == 2677u) {
        uint v2678 = (v29 + v2671);
        v2679 = min(v2678, 2097151u);
        uint v2682 = (v2659 & 65535u);
        uint v2683 = (v2670 + v2682);
        float4 v2684 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2679)).Load(v2683)), 0.0f, 0.0f, 0.0f);
        float v2685 = v2684.x;
        uint v2686 = asuint(v2685);
        v2687 = (v2686 >> 8u);
        v2690 = v2687;
        _pc = 2689u;
    }
    if (_pc == 2689u) {
        v2691 = (v2690 + v2607);
        bool v2692 = (v2561 && v2557);
        bool v2693 = (v2557 ? v2557 : v2692);
        v2694 = (v2693 ? 1023u : 0u);
        bool v2695 = (v2578 ? v2557 : true);
        bool v2696 = (v2559 ? v2695 : true);
        bool v2697 = (v2561 ? v2696 : true);
        bool v2698 = (v2557 ? v2696 : v2697);
        if (v2698) {
            v2778 = v2694;
            _pc = 2777u;
        } else {
            _pc = 2699u;
        }
    }
    if (_pc == 2699u) {
        v2700 = (60u | v2571);
        v2701 = (v2524 >> 3u);
        uint v2702 = (v2700 >> 16u);
        uint v2703 = (v2702 | v2582);
        v2704 = min(v2703, 2097151u);
        uint v2705 = (v2704 << 3u);
        float4 v2706 = float4(asfloat(g_srv_t254.Load2(v2705)), 0.0f, 0.0f);
        float v2707 = v2706.x;
        float v2708 = v2706.y;
        uint v2709 = asuint(v2707);
        v2710 = asuint(v2708);
        v2711 = (v2709 & 2147483647u);
        bool v2712 = (v2711 == 0u);
        if (v2712) {
            _pc = 2713u;
        } else {
            _pc = 2717u;
        }
    }
    if (_pc == 2713u) {
        uint v2714 = (v2704 % 4095u);
        uint v2715 = (v2714 + 1u);
        uint v2716 = (v2715 << 2u);
        g_uav_u253.Store(v2716, v2704);
        _pc = 2717u;
    }
    if (_pc == 2717u) {
        uint v2718 = (v29 + v2711);
        v2719 = min(v2718, 2097151u);
        uint v2722 = (v2700 & 65535u);
        uint v2723 = (v2710 + v2722);
        float4 v2724 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2719)).Load(v2723)), 0.0f, 0.0f, 0.0f);
        float v2725 = v2724.x;
        uint v2726 = asuint(v2725);
        uint64_t v2727 = uint64_t(v2701);
        uint64_t v2728 = (v2727 << 6ull);
        uint v2729 = uint(v2728);
        uint64_t v2730 = (v2728 >> 32ull);
        uint v2731 = uint(v2730);
        uint64_t v2732 = uint64_t(v2726);
        uint64_t v2733 = (v2732 << 8ull);
        uint v2734 = uint(v2733);
        uint64_t v2735 = (v2733 >> 32ull);
        uint v2736 = uint(v2735);
        uint v2737 = (v2734 + v2729);
        bool v2738 = (v2737 < v2734);
        bool v2739 = (v2557 ? false : v2738);
        bool v2740 = (v2578 && v2739);
        bool v2741 = (v2559 && v2740);
        bool v2742 = (v2561 && v2741);
        bool v2743 = (v2557 ? v2741 : v2742);
        uint v2744 = (v2736 + v2731);
        uint v2745 = (v2743 ? 1u : 0u);
        uint v2746 = (v2744 + v2745);
        v2747 = (48u | v2737);
        uint v2748 = (v2747 >> 16u);
        uint v2749 = (v2746 & 255u);
        uint v2750 = (v2749 << 16u);
        uint v2751 = (v2748 | v2750);
        v2752 = min(v2751, 2097151u);
        uint v2753 = (v2752 << 3u);
        float4 v2754 = float4(asfloat(g_srv_t254.Load2(v2753)), 0.0f, 0.0f);
        float v2755 = v2754.x;
        float v2756 = v2754.y;
        uint v2757 = asuint(v2755);
        v2758 = asuint(v2756);
        v2759 = (v2757 & 2147483647u);
        bool v2760 = (v2759 == 0u);
        if (v2760) {
            _pc = 2761u;
        } else {
            _pc = 2765u;
        }
    }
    if (_pc == 2761u) {
        uint v2762 = (v2752 % 4095u);
        uint v2763 = (v2762 + 1u);
        uint v2764 = (v2763 << 2u);
        g_uav_u253.Store(v2764, v2752);
        _pc = 2765u;
    }
    if (_pc == 2765u) {
        uint v2766 = (v29 + v2759);
        v2767 = min(v2766, 2097151u);
        uint v2770 = (v2747 & 65535u);
        uint v2771 = (v2758 + v2770);
        float4 v2772 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2767)).Load(v2771)), 0.0f, 0.0f, 0.0f);
        float v2773 = v2772.x;
        uint v2774 = asuint(v2773);
        v2775 = (v2774 >> 8u);
        v2778 = v2775;
        _pc = 2777u;
    }
    if (_pc == 2777u) {
        v2779 = (7u & v2524);
        bool v2780 = (v2561 ? v2557 : true);
        bool v2781 = (v2557 ? v2557 : v2780);
        if (v2781) {
            v2924 = 4294967295u;
            v2925 = 4294967295u;
            v2926 = 3212836864u;
            v2927 = 0u;
            _pc = 2923u;
        } else {
            _pc = 2782u;
        }
    }
    if (_pc == 2782u) {
        v2784 = (v2783 + v2568);
        bool v2785 = (v2784 < v2783);
        bool v2786 = (v2557 ? false : v2785);
        bool v2787 = (v2561 && v2786);
        bool v2788 = (v2557 ? false : v2787);
        uint v2789 = (v2788 ? 1u : 0u);
        uint v2790 = (v2575 + v2789);
        uint v2791 = (v2784 >> 16u);
        uint v2792 = (v2790 & 255u);
        uint v2793 = (v2792 << 16u);
        uint v2794 = (v2791 | v2793);
        v2795 = min(v2794, 2097151u);
        uint v2796 = (v2795 << 3u);
        float4 v2797 = float4(asfloat(g_srv_t254.Load2(v2796)), 0.0f, 0.0f);
        float v2798 = v2797.x;
        float v2799 = v2797.y;
        uint v2800 = asuint(v2798);
        v2801 = asuint(v2799);
        v2802 = (v2800 & 2147483647u);
        bool v2803 = (v2802 == 0u);
        if (v2803) {
            _pc = 2804u;
        } else {
            _pc = 2808u;
        }
    }
    if (_pc == 2804u) {
        uint v2805 = (v2795 % 4095u);
        uint v2806 = (v2805 + 1u);
        uint v2807 = (v2806 << 2u);
        g_uav_u253.Store(v2807, v2795);
        _pc = 2808u;
    }
    if (_pc == 2808u) {
        uint v2809 = (v29 + v2802);
        v2810 = min(v2809, 2097151u);
        uint v2813 = (v2784 & 65535u);
        uint v2814 = (v2801 + v2813);
        float4 v2815 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2810)).Load(v2814)), 0.0f, 0.0f, 0.0f);
        float v2816 = v2815.x;
        uint v2817 = asuint(v2816);
        v2818 = (65535u & v2817);
        if (v2611) {
            v2914 = 4294967295u;
            _pc = 2913u;
        } else {
            _pc = 2819u;
        }
    }
    if (_pc == 2819u) {
        v2820 = (60u | v2571);
        uint v2821 = (v2779 << 2u);
        v2822 = (v2821 + 52u);
        v2823 = (2u > v2779);
        uint v2824 = (v2820 >> 16u);
        uint v2825 = (v2824 | v2582);
        v2826 = min(v2825, 2097151u);
        uint v2827 = (v2826 << 3u);
        float4 v2828 = float4(asfloat(g_srv_t254.Load2(v2827)), 0.0f, 0.0f);
        float v2829 = v2828.x;
        float v2830 = v2828.y;
        uint v2831 = asuint(v2829);
        v2832 = asuint(v2830);
        v2833 = (v2831 & 2147483647u);
        bool v2834 = (v2833 == 0u);
        if (v2834) {
            _pc = 2835u;
        } else {
            _pc = 2839u;
        }
    }
    if (_pc == 2835u) {
        uint v2836 = (v2826 % 4095u);
        uint v2837 = (v2836 + 1u);
        uint v2838 = (v2837 << 2u);
        g_uav_u253.Store(v2838, v2826);
        _pc = 2839u;
    }
    if (_pc == 2839u) {
        uint v2840 = (v29 + v2833);
        v2841 = min(v2840, 2097151u);
        uint v2844 = (v2820 & 65535u);
        uint v2845 = (v2832 + v2844);
        float4 v2846 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2841)).Load(v2845)), 0.0f, 0.0f, 0.0f);
        float v2847 = v2846.x;
        uint v2848 = asuint(v2847);
        uint v2849 = (v2524 >> 3u);
        bool v2850 = (v2557 ? false : v2823);
        bool v2851 = (v2578 && v2850);
        bool v2852 = (v2559 && v2851);
        bool v2853 = (v2561 && v2852);
        bool v2854 = (v2557 ? v2852 : v2853);
        uint v2855 = (v2854 ? v2822 : 52u);
        uint64_t v2856 = uint64_t(v2849);
        uint64_t v2857 = (v2856 << 6ull);
        uint v2858 = uint(v2857);
        uint64_t v2859 = (v2857 >> 32ull);
        uint v2860 = uint(v2859);
        uint64_t v2861 = uint64_t(v2848);
        uint64_t v2862 = (v2861 << 8ull);
        uint v2863 = uint(v2862);
        uint64_t v2864 = (v2862 >> 32ull);
        uint v2865 = uint(v2864);
        uint v2866 = (v2855 + v2858);
        bool v2867 = (v2866 < v2855);
        bool v2868 = (v2557 ? false : v2867);
        bool v2869 = (v2578 && v2868);
        bool v2870 = (v2559 && v2869);
        bool v2871 = (v2561 && v2870);
        bool v2872 = (v2557 ? v2870 : v2871);
        uint v2873 = (v2872 ? 1u : 0u);
        uint v2874 = (v2860 + v2873);
        v2875 = (v2866 + v2863);
        bool v2876 = (v2875 < v2866);
        bool v2877 = (v2557 ? false : v2876);
        bool v2878 = (v2578 && v2877);
        bool v2879 = (v2559 && v2878);
        bool v2880 = (v2561 && v2879);
        bool v2881 = (v2557 ? v2879 : v2880);
        uint v2882 = (v2874 + v2865);
        uint v2883 = (v2881 ? 1u : 0u);
        uint v2884 = (v2882 + v2883);
        uint v2885 = (v2875 >> 16u);
        uint v2886 = (v2884 & 255u);
        uint v2887 = (v2886 << 16u);
        uint v2888 = (v2885 | v2887);
        v2889 = min(v2888, 2097151u);
        uint v2890 = (v2889 << 3u);
        float4 v2891 = float4(asfloat(g_srv_t254.Load2(v2890)), 0.0f, 0.0f);
        float v2892 = v2891.x;
        float v2893 = v2891.y;
        uint v2894 = asuint(v2892);
        v2895 = asuint(v2893);
        v2896 = (v2894 & 2147483647u);
        bool v2897 = (v2896 == 0u);
        if (v2897) {
            _pc = 2898u;
        } else {
            _pc = 2902u;
        }
    }
    if (_pc == 2898u) {
        uint v2899 = (v2889 % 4095u);
        uint v2900 = (v2899 + 1u);
        uint v2901 = (v2900 << 2u);
        g_uav_u253.Store(v2901, v2889);
        _pc = 2902u;
    }
    if (_pc == 2902u) {
        uint v2903 = (v29 + v2896);
        v2904 = min(v2903, 2097151u);
        uint v2907 = (v2875 & 65535u);
        uint v2908 = (v2895 + v2907);
        float4 v2909 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v2904)).Load(v2908)), 0.0f, 0.0f, 0.0f);
        float v2910 = v2909.x;
        v2911 = asuint(v2910);
        v2914 = v2911;
        _pc = 2913u;
    }
    if (_pc == 2913u) {
        bool v2915 = (254u == v2523);
        float v2916 = (asfloat(0x38d1b717u) + v2552);
        v2917 = asuint(v2916);
        bool v2918 = (v2557 ? false : v2915);
        bool v2919 = (v2561 && v2918);
        bool v2920 = (v2557 ? false : v2919);
        v2921 = (v2920 ? 1u : 0u);
        v2924 = v2818;
        v2925 = v2914;
        v2926 = v2917;
        v2927 = v2921;
        _pc = 2923u;
    }
    if (_pc == 2923u) {
        v2934 = v2555;
        v2935 = v2778;
        v2936 = v2924;
        v2937 = v2521;
        v2938 = 1u;
        v2939 = v2925;
        v2940 = v2926;
        v2941 = v2927;
        v2942 = v2514;
        v2943 = v2522;
        v2944 = v2532;
        v2945 = v2691;
        v2946 = v2534;
        v2947 = v2535;
        v2948 = v2536;
        v2949 = v2537;
        v2950 = v2538;
        v2951 = v2542;
        v2952 = v2544;
        v2953 = v2545;
        _pc = 2933u;
    }
    if (_pc == 2933u) {
        v2955 = v2934;
        v2956 = 0u;
        v2957 = v2935;
        v2958 = v2936;
        v2959 = v2937;
        v2960 = v2938;
        v2961 = v2939;
        v2962 = v2940;
        v2963 = v2941;
        v2964 = v2942;
        v2965 = v2938;
        v2966 = v2943;
        v2967 = v2944;
        v2968 = v2945;
        v2969 = v2946;
        v2970 = v2947;
        v2971 = v2948;
        v2972 = v2949;
        v2973 = v2950;
        v2974 = v2951;
        v2975 = v2952;
        v2976 = v2953;
        _pc = 2954u;
    }
    if (_pc == 2954u) {
        if (v598) {
            v7500 = v2955;
            v7501 = v2956;
            v7502 = v2957;
            v7503 = v2958;
            v7504 = v2959;
            v7505 = v2960;
            v7506 = v2961;
            v7507 = v2962;
            v7508 = v2963;
            v7509 = v2964;
            v7510 = v2965;
            v7511 = 0u;
            v7512 = v2966;
            v7513 = 0u;
            v7514 = v2968;
            v7515 = v2969;
            v7516 = v2970;
            v7517 = v2971;
            v7518 = v2972;
            v7519 = v2973;
            v7520 = v2974;
            v7521 = v2975;
            _pc = 7499u;
        } else {
            _pc = 2977u;
        }
    }
    if (_pc == 2977u) {
        bool v2978 = (v569 || v591);
        bool v2979 = (v547 || v2978);
        if (v2979) {
            v7500 = 31u;
            v7501 = 0u;
            v7502 = 4294967295u;
            v7503 = 4294967295u;
            v7504 = 0u;
            v7505 = 0u;
            v7506 = 4294967295u;
            v7507 = 3212836864u;
            v7508 = 0u;
            v7509 = 0u;
            v7510 = 0u;
            v7511 = 0u;
            v7512 = v2966;
            v7513 = 0u;
            v7514 = 4294967295u;
            v7515 = v2969;
            v7516 = v2970;
            v7517 = v2971;
            v7518 = v2972;
            v7519 = v2973;
            v7520 = v2974;
            v7521 = v2975;
            _pc = 7499u;
        } else {
            _pc = 2980u;
        }
    }
    if (_pc == 2980u) {
        uint v2981 = (516u >> v566);
        uint v2982 = (v2981 & 1u);
        bool v2983 = (v2982 != 0u);
        uint v2984 = (516u >> v544);
        uint v2985 = (v2984 & 1u);
        bool v2986 = (v2985 != 0u);
        uint v2987 = (516u >> v588);
        uint v2988 = (v2987 & 1u);
        bool v2989 = (v2988 != 0u);
        bool v2990 = (v2986 || v2989);
        bool v2991 = (v2983 || v2990);
        if (v2991) {
            v7500 = 31u;
            v7501 = 0u;
            v7502 = 4294967295u;
            v7503 = 4294967295u;
            v7504 = 0u;
            v7505 = 0u;
            v7506 = 4294967295u;
            v7507 = 3212836864u;
            v7508 = 0u;
            v7509 = 0u;
            v7510 = 0u;
            v7511 = 0u;
            v7512 = v2966;
            v7513 = 0u;
            v7514 = 4294967295u;
            v7515 = v2969;
            v7516 = v2970;
            v7517 = v2971;
            v7518 = v2972;
            v7519 = v2973;
            v7520 = v2974;
            v7521 = v2975;
            _pc = 7499u;
        } else {
            _pc = 2992u;
        }
    }
    if (_pc == 2992u) {
        uint v2993 = (v249 >> 23u);
        uint v2994 = (v2993 & 255u);
        uint v2995 = (v249 & 8388607u);
        uint v2996 = (v249 >> 31u);
        bool v2997 = (v2994 == 0u);
        bool v2998 = (v2994 == 255u);
        bool v2999 = (v2995 == 0u);
        uint v3000 = (v249 & 4194304u);
        bool v3001 = (v3000 != 0u);
        uint v3002 = (v2999 ? 6u : 7u);
        uint v3003 = (v2997 ? v3002 : 8u);
        uint v3004 = (v2998 ? 9u : v3003);
        uint v3005 = (11u - v3004);
        bool v3006 = (v2996 != 0u);
        uint v3007 = (v3006 ? v3005 : v3004);
        uint v3008 = (v3001 ? 1u : 0u);
        bool v3009 = (v2999 != true);
        bool v3010 = (v3009 && v2998);
        v3011 = (v3010 ? v3008 : v3007);
        uint v3012 = (3u >> v3011);
        uint v3013 = (v3012 & 1u);
        bool v3014 = (v3013 != 0u);
        uint v3015 = (v238 >> 23u);
        uint v3016 = (v3015 & 255u);
        uint v3017 = (v238 & 8388607u);
        uint v3018 = (v238 >> 31u);
        bool v3019 = (v3016 == 0u);
        bool v3020 = (v3016 == 255u);
        bool v3021 = (v3017 == 0u);
        uint v3022 = (v238 & 4194304u);
        bool v3023 = (v3022 != 0u);
        uint v3024 = (v3021 ? 6u : 7u);
        uint v3025 = (v3019 ? v3024 : 8u);
        uint v3026 = (v3020 ? 9u : v3025);
        uint v3027 = (11u - v3026);
        bool v3028 = (v3018 != 0u);
        uint v3029 = (v3028 ? v3027 : v3026);
        uint v3030 = (v3023 ? 1u : 0u);
        bool v3031 = (v3021 != true);
        bool v3032 = (v3031 && v3020);
        v3033 = (v3032 ? v3030 : v3029);
        uint v3034 = (3u >> v3033);
        uint v3035 = (v3034 & 1u);
        bool v3036 = (v3035 != 0u);
        uint v3037 = (v254 >> 23u);
        uint v3038 = (v3037 & 255u);
        uint v3039 = (v254 & 8388607u);
        uint v3040 = (v254 >> 31u);
        bool v3041 = (v3038 == 0u);
        bool v3042 = (v3038 == 255u);
        bool v3043 = (v3039 == 0u);
        uint v3044 = (v254 & 4194304u);
        bool v3045 = (v3044 != 0u);
        uint v3046 = (v3043 ? 6u : 7u);
        uint v3047 = (v3041 ? v3046 : 8u);
        uint v3048 = (v3042 ? 9u : v3047);
        uint v3049 = (11u - v3048);
        bool v3050 = (v3040 != 0u);
        uint v3051 = (v3050 ? v3049 : v3048);
        uint v3052 = (v3045 ? 1u : 0u);
        bool v3053 = (v3043 != true);
        bool v3054 = (v3053 && v3042);
        v3055 = (v3054 ? v3052 : v3051);
        uint v3056 = (3u >> v3055);
        uint v3057 = (v3056 & 1u);
        bool v3058 = (v3057 != 0u);
        bool v3059 = (v3036 || v3058);
        bool v3060 = (v3014 || v3059);
        if (v3060) {
            v7500 = 31u;
            v7501 = 0u;
            v7502 = 4294967295u;
            v7503 = 4294967295u;
            v7504 = 0u;
            v7505 = 0u;
            v7506 = 4294967295u;
            v7507 = 3212836864u;
            v7508 = 0u;
            v7509 = 0u;
            v7510 = 0u;
            v7511 = 0u;
            v7512 = v2966;
            v7513 = 0u;
            v7514 = 4294967295u;
            v7515 = v2969;
            v7516 = v2970;
            v7517 = v2971;
            v7518 = v2972;
            v7519 = v2973;
            v7520 = v2974;
            v7521 = v2975;
            _pc = 7499u;
        } else {
            _pc = 3061u;
        }
    }
    if (_pc == 3061u) {
        uint v3062 = (516u >> v3011);
        uint v3063 = (v3062 & 1u);
        bool v3064 = (v3063 != 0u);
        uint v3065 = (516u >> v3033);
        uint v3066 = (v3065 & 1u);
        bool v3067 = (v3066 != 0u);
        uint v3068 = (516u >> v3055);
        uint v3069 = (v3068 & 1u);
        bool v3070 = (v3069 != 0u);
        bool v3071 = (v3067 || v3070);
        bool v3072 = (v3064 || v3071);
        if (v3072) {
            v7500 = 31u;
            v7501 = 0u;
            v7502 = 4294967295u;
            v7503 = 4294967295u;
            v7504 = 0u;
            v7505 = 0u;
            v7506 = 4294967295u;
            v7507 = 3212836864u;
            v7508 = 0u;
            v7509 = 0u;
            v7510 = 0u;
            v7511 = 0u;
            v7512 = v2966;
            v7513 = 0u;
            v7514 = 4294967295u;
            v7515 = v2969;
            v7516 = v2970;
            v7517 = v2971;
            v7518 = v2972;
            v7519 = v2973;
            v7520 = v2974;
            v7521 = v2975;
            _pc = 7499u;
        } else {
            _pc = 3073u;
        }
    }
    if (_pc == 3073u) {
        uint v3074 = WaveGetLaneIndex();
        uint v3075 = (v3074 & 31u);
        uint v3076 = (v3075 & 31u);
        uint v3077 = (1u << v3076);
        uint v3078 = (v3077 - 1u);
        bool v3079 = (v3075 >= 32u);
        uint v3080 = (v3079 ? 4294967295u : v3078);
        v3081 = countbits(v3080);
        v3082 = mad(asfloat(0x38d1b717u), v233, v366);
        v3083 = asuint(v3082);
        v3084 = mad(asfloat(0x38d1b717u), v245, v369);
        v3085 = asuint(v3084);
        v3086 = mad(asfloat(0x38d1b717u), v253, v372);
        v3087 = asuint(v3086);
        bool v3112 = (v3111 == 0u);
        if (v3112) {
            _pc = 3113u;
        } else {
            _pc = 3117u;
        }
    }
    if (_pc == 3113u) {
        uint v3114 = (v3104 % 4095u);
        uint v3115 = (v3114 + 1u);
        uint v3116 = (v3115 << 2u);
        g_uav_u253.Store(v3116, v3104);
        _pc = 3117u;
    }
    if (_pc == 3117u) {
        float4 v3124 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3119)).Load(v3123)), 0.0f, 0.0f, 0.0f);
        float v3125 = v3124.x;
        v3126 = asuint(v3125);
        v3127 = (v3081 << 2u);
        uint v3128 = (v3127 >> 2u);
        v3129 = v3128;
        lds[v3129] = 4294967295u;
        v3131 = 0u;
        v3132 = 0u;
        v3133 = 1176256512u;
        v3134 = 0u;
        v3135 = 1176256512u;
        v3136 = 1176256512u;
        v3137 = 0u;
        v3138 = 31u;
        v3139 = v3083;
        v3140 = 0u;
        v3141 = 0u;
        v3142 = 1176256512u;
        v3143 = 0u;
        v3144 = 0u;
        v3145 = 0u;
        v3146 = 0u;
        v3147 = v2966;
        v3148 = v2967;
        v3149 = 4294967295u;
        v3150 = v2969;
        v3151 = v2970;
        v3152 = v3085;
        v3153 = v3087;
        v3154 = v238;
        v3155 = v249;
        v3156 = v254;
        v3157 = v3127;
        v3158 = 0u;
        v3159 = v3126;
        v3160 = 0u;
        v3161 = v3096;
        v3162 = 0u;
        v3163 = v3126;
        v3164 = v2975;
        v3165 = v2976;
        v3166 = 4294967295u;
        v3167 = 4294967295u;
        v3168 = 4294967295u;
        v3169 = 0u;
        v3170 = 0u;
        _pc = 3130u;
    }
    if (_pc == 3130u) {
        while (true) {
            v3171 = (v3132 + 1u);
            bool v3172 = (int(1u) > int(v3163));
            if (v3172) {
                _pc = 3174u;
            } else {
                v3419 = v3157;
                v3420 = v3159;
                v3421 = 3u;
                v3422 = v3162;
                v3423 = v3163;
                v3424 = v3164;
                v3425 = v3165;
                _pc = 3418u;
            }
            if (_pc == 3174u) {
                uint v3175 = (2044u & v3157);
                uint v3176 = (v3157 >> 7u);
                v3177 = (v3176 & 4095u);
                uint v3178 = (v3175 >> 2u);
                uint v3179 = v3178;
                InterlockedExchange(lds[v3179], 4294967295u, v3180);
                bool v3181 = (int(0u) < int(v3180));
                uint v3182 = (v3157 >> 20u);
                uint v3183 = (v3181 ? v3182 : v3175);
                uint v3184 = (4294967168u + v3157);
                uint v3185 = (v3181 ? v3184 : v3157);
                uint v3186 = uint(int(v3180) >> int(2u));
                uint v3187 = (v3186 & 1u);
                uint v3188 = (v3187 << 31u);
                uint v3189 = uint(int(v3188) >> int(31u));
                v3190 = (v3181 ? v3189 : v3165);
                bool v3191 = (v3177 == v3183);
                uint v3192 = (v3185 & 524287u);
                uint v3193 = (v3181 ? v3192 : v3175);
                uint v3194 = (v3190 ^ 4294967295u);
                uint v3195 = (v3190 & v3180);
                uint v3196 = (v3194 & v3159);
                uint v3197 = (v3195 | v3196);
                v3198 = (v3181 ? v3197 : v3159);
                bool v3199 = (v3181 && v3191);
                uint v3200 = (v3199 ? v3193 : v3185);
                v3201 = (v3181 ? v3200 : v3157);
                uint v3202 = (v3199 ? 4u : 3u);
                v3203 = (v3181 ? v3202 : v3175);
                if (v3181) {
                    v3419 = v3201;
                    v3420 = v3198;
                    v3421 = v3203;
                    v3422 = v3162;
                    v3423 = v3180;
                    v3424 = v3177;
                    v3425 = v3190;
                    _pc = 3418u;
                } else {
                    _pc = 3204u;
                }
            }
            if (_pc == 3204u) {
                bool v3205 = (0u != v3177);
                if (v3205) {
                    _pc = 3207u;
                } else {
                    v3419 = v3201;
                    v3420 = v3198;
                    v3421 = 0u;
                    v3422 = v3162;
                    v3423 = v3180;
                    v3424 = v3177;
                    v3425 = v3190;
                    _pc = 3418u;
                }
            }
            if (_pc == 3207u) {
                uint v3208 = (2044u & v3201);
                uint64_t v3209 = uint64_t(v3161);
                uint64_t v3210 = (v3209 << 8ull);
                v3211 = uint(v3210);
                uint64_t v3212 = (v3210 >> 32ull);
                v3213 = uint(v3212);
                v3214 = (262144u | v3208);
                bool v3215 = (0u == v3162);
                if (v3215) {
                    _pc = 3217u;
                } else {
                    v3276 = v3162;
                    v3277 = v3190;
                    _pc = 3275u;
                }
            }
            if (_pc == 3217u) {
                v3218 = (52u | v3211);
                v3219 = (56u | v3211);
                uint v3220 = (v3218 >> 16u);
                uint v3221 = (v3213 & 255u);
                v3222 = (v3221 << 16u);
                uint v3223 = (v3220 | v3222);
                v3224 = min(v3223, 2097151u);
                uint v3225 = (v3224 << 3u);
                float4 v3226 = float4(asfloat(g_srv_t254.Load2(v3225)), 0.0f, 0.0f);
                float v3227 = v3226.x;
                float v3228 = v3226.y;
                uint v3229 = asuint(v3227);
                v3230 = asuint(v3228);
                v3231 = (v3229 & 2147483647u);
                bool v3232 = (v3231 == 0u);
                if (v3232) {
                    _pc = 3233u;
                } else {
                    _pc = 3237u;
                }
            }
            if (_pc == 3233u) {
                uint v3234 = (v3224 % 4095u);
                uint v3235 = (v3234 + 1u);
                uint v3236 = (v3235 << 2u);
                g_uav_u253.Store(v3236, v3224);
                _pc = 3237u;
            }
            if (_pc == 3237u) {
                uint v3238 = (v29 + v3231);
                v3239 = min(v3238, 2097151u);
                uint v3242 = (v3218 & 65535u);
                uint v3243 = (v3230 + v3242);
                float4 v3244 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3239)).Load(v3243)), 0.0f, 0.0f, 0.0f);
                float v3245 = v3244.x;
                v3246 = asuint(v3245);
                uint v3247 = (v3219 >> 16u);
                uint v3248 = (v3247 | v3222);
                v3249 = min(v3248, 2097151u);
                uint v3250 = (v3249 << 3u);
                float4 v3251 = float4(asfloat(g_srv_t254.Load2(v3250)), 0.0f, 0.0f);
                float v3252 = v3251.x;
                float v3253 = v3251.y;
                uint v3254 = asuint(v3252);
                v3255 = asuint(v3253);
                v3256 = (v3254 & 2147483647u);
                bool v3257 = (v3256 == 0u);
                if (v3257) {
                    _pc = 3258u;
                } else {
                    _pc = 3262u;
                }
            }
            if (_pc == 3258u) {
                uint v3259 = (v3249 % 4095u);
                uint v3260 = (v3259 + 1u);
                uint v3261 = (v3260 << 2u);
                g_uav_u253.Store(v3261, v3249);
                _pc = 3262u;
            }
            if (_pc == 3262u) {
                uint v3263 = (v29 + v3256);
                v3264 = min(v3263, 2097151u);
                uint v3267 = (v3219 & 65535u);
                uint v3268 = (v3255 + v3267);
                float4 v3269 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3264)).Load(v3268)), 0.0f, 0.0f, 0.0f);
                float v3270 = v3269.x;
                uint v3271 = asuint(v3270);
                uint v3272 = (v3246 >> 6u);
                uint v3273 = (v3271 >> 2u);
                v3274 = (v3272 - v3273);
                v3276 = v3274;
                v3277 = v3219;
                _pc = 3275u;
            }
            if (_pc == 3275u) {
                uint v3278 = (v3198 >> 3u);
                uint v3279 = (v3278 - v3276);
                uint v3280 = (v3279 << 2u);
                v3281 = (v3280 + v3211);
                bool v3282 = (v3281 < v3280);
                uint v3283 = (v3282 ? 1u : 0u);
                v3284 = (v3213 + v3283);
                uint v3285 = (v3281 >> 16u);
                uint v3286 = (v3284 & 255u);
                uint v3287 = (v3286 << 16u);
                uint v3288 = (v3285 | v3287);
                v3289 = min(v3288, 2097151u);
                uint v3290 = (v3289 << 3u);
                float4 v3291 = float4(asfloat(g_srv_t254.Load2(v3290)), 0.0f, 0.0f);
                float v3292 = v3291.x;
                float v3293 = v3291.y;
                uint v3294 = asuint(v3292);
                v3295 = asuint(v3293);
                v3296 = (v3294 & 2147483647u);
                bool v3297 = (v3296 == 0u);
                if (v3297) {
                    _pc = 3298u;
                } else {
                    _pc = 3302u;
                }
            }
            if (_pc == 3298u) {
                uint v3299 = (v3289 % 4095u);
                uint v3300 = (v3299 + 1u);
                uint v3301 = (v3300 << 2u);
                g_uav_u253.Store(v3301, v3289);
                _pc = 3302u;
            }
            if (_pc == 3302u) {
                uint v3303 = (v29 + v3296);
                v3304 = min(v3303, 2097151u);
                uint v3307 = (v3281 & 65535u);
                uint v3308 = (v3295 + v3307);
                float4 v3309 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3304)).Load(v3308)), 0.0f, 0.0f, 0.0f);
                float v3310 = v3309.x;
                v3311 = asuint(v3310);
                bool v3312 = (int(1u) > int(v3311));
                if (v3312) {
                    _pc = 3314u;
                } else {
                    v3419 = v3214;
                    v3420 = v3198;
                    v3421 = 3u;
                    v3422 = v3276;
                    v3423 = v3311;
                    v3424 = v3284;
                    v3425 = v3277;
                    _pc = 3418u;
                }
            }
            if (_pc == 3314u) {
                bool v3315 = (int(0u) < int(v3137));
                if (v3315) {
                    _pc = 3317u;
                } else {
                    v3413 = 0u;
                    v3414 = v3276;
                    v3415 = v3311;
                    v3416 = v3284;
                    _pc = 3412u;
                }
            }
            if (_pc == 3317u) {
                bool v3331 = (v3330 == 0u);
                if (v3331) {
                    _pc = 3332u;
                } else {
                    _pc = 3336u;
                }
            }
            if (_pc == 3332u) {
                uint v3333 = (v3323 % 4095u);
                uint v3334 = (v3333 + 1u);
                uint v3335 = (v3334 << 2u);
                g_uav_u253.Store(v3335, v3323);
                _pc = 3336u;
            }
            if (_pc == 3336u) {
                float4 v3343 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3338)).Load(v3342)), 0.0f, 0.0f, 0.0f);
                float v3344 = v3343.x;
                v3345 = asuint(v3344);
                bool v3356 = (v3355 == 0u);
                if (v3356) {
                    _pc = 3357u;
                } else {
                    _pc = 3361u;
                }
            }
            if (_pc == 3357u) {
                uint v3358 = (v3348 % 4095u);
                uint v3359 = (v3358 + 1u);
                uint v3360 = (v3359 << 2u);
                g_uav_u253.Store(v3360, v3348);
                _pc = 3361u;
            }
            if (_pc == 3361u) {
                float4 v3368 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3363)).Load(v3367)), 0.0f, 0.0f, 0.0f);
                float v3369 = v3368.x;
                v3370 = asuint(v3369);
                uint v3371 = (v3137 >> 3u);
                uint64_t v3372 = uint64_t(v3371);
                uint64_t v3373 = (v3372 << 6ull);
                uint v3374 = uint(v3373);
                uint64_t v3375 = (v3373 >> 32ull);
                uint v3376 = uint(v3375);
                v3377 = (v3320 + v3374);
                bool v3378 = (v3377 < v3320);
                uint v3379 = (v3099 + v3376);
                uint v3380 = (v3378 ? 1u : 0u);
                uint v3381 = (v3379 + v3380);
                uint v3382 = (v3377 >> 16u);
                uint v3383 = (v3381 & 255u);
                uint v3384 = (v3383 << 16u);
                uint v3385 = (v3382 | v3384);
                v3386 = min(v3385, 2097151u);
                uint v3387 = (v3386 << 3u);
                float4 v3388 = float4(asfloat(g_srv_t254.Load2(v3387)), 0.0f, 0.0f);
                float v3389 = v3388.x;
                float v3390 = v3388.y;
                uint v3391 = asuint(v3389);
                v3392 = asuint(v3390);
                v3393 = (v3391 & 2147483647u);
                bool v3394 = (v3393 == 0u);
                if (v3394) {
                    _pc = 3395u;
                } else {
                    _pc = 3399u;
                }
            }
            if (_pc == 3395u) {
                uint v3396 = (v3386 % 4095u);
                uint v3397 = (v3396 + 1u);
                uint v3398 = (v3397 << 2u);
                g_uav_u253.Store(v3398, v3386);
                _pc = 3399u;
            }
            if (_pc == 3399u) {
                uint v3400 = (v29 + v3393);
                v3401 = min(v3400, 2097151u);
                uint v3404 = (v3377 & 65535u);
                uint v3405 = (v3392 + v3404);
                float4 v3406 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3401)).Load(v3405)), 0.0f, 0.0f, 0.0f);
                float v3407 = v3406.x;
                v3408 = asuint(v3407);
                uint v3409 = (v3345 >> 6u);
                uint v3410 = (v3370 >> 2u);
                v3411 = (v3409 - v3410);
                v3413 = 4u;
                v3414 = v3411;
                v3415 = v3408;
                v3416 = v3370;
                _pc = 3412u;
            }
            if (_pc == 3412u) {
                v3419 = v3214;
                v3420 = v3137;
                v3421 = v3413;
                v3422 = v3414;
                v3423 = v3415;
                v3424 = v3416;
                v3425 = v3277;
                _pc = 3418u;
            }
            if (_pc == 3418u) {
                bool v3426 = (v520 > v3171);
                uint v3427 = (v3426 ? v3421 : 0u);
                bool v3428 = (4u == v3427);
                v3429 = (v3428 ? 3u : v3427);
                v3430 = (v3428 ? v3096 : v3161);
                v3431 = (v3428 ? v238 : v3154);
                v3432 = (v3428 ? v249 : v3155);
                v3433 = (v3428 ? v254 : v3156);
                v3434 = (v3428 ? v3083 : v3139);
                v3435 = (v3428 ? v3085 : v3152);
                v3436 = (v3428 ? v3087 : v3153);
                v3437 = (v3428 ? 0u : v3137);
                bool v3438 = (3u == v3429);
                if (v3438) {
                    _pc = 3440u;
                } else {
                    v5125 = v3133;
                    v5126 = v3134;
                    v5127 = v3135;
                    v5128 = v3136;
                    v5129 = v3437;
                    v5130 = v3138;
                    v5131 = v3434;
                    v5132 = v3140;
                    v5133 = v3141;
                    v5134 = v3142;
                    v5135 = v3143;
                    v5136 = v3144;
                    v5137 = v3145;
                    v5138 = v3146;
                    v5139 = v3147;
                    v5140 = v3148;
                    v5141 = v3149;
                    v5142 = v3150;
                    v5143 = v3151;
                    v5144 = v3435;
                    v5145 = v3436;
                    v5146 = v3431;
                    v5147 = v3432;
                    v5148 = v3433;
                    v5149 = v3419;
                    v5150 = v3158;
                    v5151 = v3420;
                    v5152 = v3160;
                    v5153 = v3430;
                    v5154 = v3429;
                    v5155 = v3422;
                    v5156 = v3423;
                    v5157 = v3424;
                    v5158 = v3425;
                    v5159 = v3166;
                    v5160 = v3167;
                    v5161 = v3168;
                    v5162 = v3169;
                    v5163 = v3170;
                    _pc = 5124u;
                }
            }
            if (_pc == 3440u) {
                v3441 = asfloat(v3431);
                v3442 = (1.0f / v3441);
                uint v3443 = reversebits(1u);
                v3444 = uint64_t(v3430);
                uint64_t v3445 = (v3444 << 5ull);
                uint v3446 = uint(v3445);
                uint64_t v3447 = (v3445 >> 32ull);
                uint v3448 = uint(v3447);
                v3449 = asfloat(v3432);
                v3450 = (1.0f / v3449);
                v3451 = (6u & v3423);
                v3452 = asfloat(v3433);
                v3453 = (1.0f / v3452);
                v3454 = (v3446 + v3423);
                bool v3455 = (v3454 < v3446);
                uint v3456 = (v3455 ? 1u : 0u);
                uint v3457 = (v3448 + v3456);
                v3458 = asfloat(v3147);
                v3459 = asfloat(v3434);
                v3460 = asfloat(v3435);
                v3461 = asfloat(v3436);
                uint v3462 = (v3443 & 255u);
                uint64_t v3463 = uint64_t(v3462);
                uint64_t v3464 = (v3463 << 32ull);
                uint64_t v3465 = (v3464 << 8ull);
                uint64_t v3466 = uint64_t(v3454);
                uint64_t v3467 = uint64_t(v3457);
                uint64_t v3468 = (v3467 << 32ull);
                uint64_t v3469 = (v3466 | v3468);
                uint64_t v3470 = (v3469 >> 3ull);
                uint64_t v3471 = (v3470 << 6ull);
                uint64_t v3472 = (v3465 + v3471);
                v3473 = uint(v3472);
                uint64_t v3474 = (v3472 >> 32ull);
                v3475 = uint(v3474);
                uint v3476 = (v3473 >> 16u);
                uint v3477 = (v3475 & 255u);
                uint v3478 = (v3477 << 16u);
                uint v3479 = (v3476 | v3478);
                v3480 = min(v3479, 2097151u);
                uint v3481 = (v3480 << 3u);
                float4 v3482 = float4(asfloat(g_srv_t254.Load2(v3481)), 0.0f, 0.0f);
                float v3483 = v3482.x;
                float v3484 = v3482.y;
                uint v3485 = asuint(v3483);
                v3486 = asuint(v3484);
                v3487 = (v3485 & 2147483647u);
                bool v3488 = (v3487 == 0u);
                if (v3488) {
                    _pc = 3489u;
                } else {
                    _pc = 3493u;
                }
            }
            if (_pc == 3489u) {
                uint v3490 = (v3480 % 4095u);
                uint v3491 = (v3490 + 1u);
                uint v3492 = (v3491 << 2u);
                g_uav_u253.Store(v3492, v3480);
                _pc = 3493u;
            }
            if (_pc == 3493u) {
                v3494 = (v3487 != 0u);
                uint v3495 = (v29 + v3487);
                v3496 = min(v3495, 2097151u);
                uint v3499 = (v3473 & 65535u);
                v3500 = (v3486 + v3499);
                v3501 = (v3454 & 7u);
                uint v3502 = (v3454 & 6u);
                bool v3503 = (v3502 == 4u);
                v3504 = (v3501 < 4u);
                if (v3503) {
                    _pc = 3666u;
                } else {
                    _pc = 3505u;
                }
            }
            if (_pc == 3505u) {
                if (v3504) {
                    _pc = 3506u;
                } else {
                    v4008 = 2139095040u;
                    v4009 = 1065353216u;
                    v4010 = 0u;
                    v4011 = 0u;
                    _pc = 4007u;
                }
            }
            if (_pc == 3666u) {
                float4 v3667 = asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load4(v3500));
                float v3668 = v3667.x;
                v3669 = asuint(v3668);
                float v3670 = v3667.y;
                v3671 = asuint(v3670);
                float v3672 = v3667.z;
                v3673 = asuint(v3672);
                float v3674 = v3667.w;
                v3675 = asuint(v3674);
                bool v3676 = (v3501 == 5u);
                if (v3676) {
                    _pc = 3744u;
                } else {
                    _pc = 3677u;
                }
            }
            if (_pc == 3506u) {
                uint v3507 = (v3500 + 60u);
                float4 v3508 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load(v3507)), 0.0f, 0.0f, 0.0f);
                float v3509 = v3508.x;
                uint v3510 = asuint(v3509);
                uint v3511 = (v3501 << 3u);
                uint v3512 = (v3510 >> v3511);
                uint v3513 = (v3512 & 3u);
                uint v3514 = (v3512 >> 2u);
                uint v3515 = (v3514 & 3u);
                uint v3516 = (3u - v3513);
                uint v3517 = (v3516 - v3515);
                uint v3518 = (v3517 & 3u);
                bool v3519 = (v3501 == 0u);
                bool v3520 = (v3501 == 1u);
                bool v3521 = (v3501 == 2u);
                uint v3522 = (v3521 ? 1074u : 66u);
                uint v3523 = (v3520 ? 561u : v3522);
                uint v3524 = (v3519 ? 528u : v3523);
                uint v3525 = (v3518 << 2u);
                uint v3526 = (v3524 >> v3525);
                uint v3527 = (v3526 & 15u);
                uint v3528 = (v3527 * 12u);
                uint v3529 = (v3500 + v3528);
                float4 v3530 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load3(v3529)), 0.0f);
                float v3531 = v3530.x;
                float v3532 = v3530.y;
                float v3533 = v3530.z;
                float v3534 = (v3531 - v3459);
                float v3535 = (v3532 - v3460);
                float v3536 = (v3533 - v3461);
                uint v3537 = (v3513 << 2u);
                uint v3538 = (v3524 >> v3537);
                uint v3539 = (v3538 & 15u);
                uint v3540 = (v3539 * 12u);
                uint v3541 = (v3500 + v3540);
                float4 v3542 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load3(v3541)), 0.0f);
                float v3543 = v3542.x;
                float v3544 = v3542.y;
                float v3545 = v3542.z;
                float v3546 = (v3543 - v3459);
                float v3547 = (v3544 - v3460);
                float v3548 = (v3545 - v3461);
                uint v3549 = (v3515 << 2u);
                uint v3550 = (v3524 >> v3549);
                uint v3551 = (v3550 & 15u);
                uint v3552 = (v3551 * 12u);
                uint v3553 = (v3500 + v3552);
                float4 v3554 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load3(v3553)), 0.0f);
                float v3555 = v3554.x;
                float v3556 = v3554.y;
                float v3557 = v3554.z;
                float v3558 = (v3555 - v3459);
                float v3559 = (v3556 - v3460);
                float v3560 = (v3557 - v3461);
                float v3561 = abs(v3441);
                float v3562 = abs(v3449);
                float v3563 = abs(v3452);
                bool v3564 = (v3561 >= v3562);
                bool v3565 = (v3561 >= v3563);
                bool v3566 = (v3562 >= v3563);
                bool v3567 = (v3564 && v3565);
                bool v3568 = (v3564 != true);
                bool v3569 = (v3568 && v3566);
                float v3570 = (v3569 ? v3449 : v3452);
                float v3571 = (v3567 ? v3441 : v3570);
                bool v3572 = (v3571 < 0.0f);
                float v3573 = (v3569 ? v3452 : v3441);
                float v3574 = (v3567 ? v3449 : v3573);
                float v3575 = (v3569 ? v3441 : v3449);
                float v3576 = (v3567 ? v3452 : v3575);
                float v3577 = (v3572 ? v3576 : v3574);
                float v3578 = (v3572 ? v3574 : v3576);
                float v3579 = (v3569 ? v3450 : v3453);
                float v3580 = (v3567 ? v3442 : v3579);
                float v3581 = (v3577 * v3580);
                float v3582 = (v3578 * v3580);
                float v3583 = (v3569 ? v3536 : v3534);
                float v3584 = (v3567 ? v3535 : v3583);
                float v3585 = (v3569 ? v3534 : v3535);
                float v3586 = (v3567 ? v3536 : v3585);
                float v3587 = (v3572 ? v3586 : v3584);
                float v3588 = (v3572 ? v3584 : v3586);
                float v3589 = (v3569 ? v3535 : v3536);
                float v3590 = (v3567 ? v3534 : v3589);
                float v3591 = (v3581 * v3590);
                float v3592 = (v3587 - v3591);
                float v3593 = (v3582 * v3590);
                float v3594 = (v3588 - v3593);
                float v3595 = (v3580 * v3590);
                float v3596 = (v3569 ? v3548 : v3546);
                float v3597 = (v3567 ? v3547 : v3596);
                float v3598 = (v3569 ? v3546 : v3547);
                float v3599 = (v3567 ? v3548 : v3598);
                float v3600 = (v3572 ? v3599 : v3597);
                float v3601 = (v3572 ? v3597 : v3599);
                float v3602 = (v3569 ? v3547 : v3548);
                float v3603 = (v3567 ? v3546 : v3602);
                float v3604 = (v3581 * v3603);
                float v3605 = (v3600 - v3604);
                float v3606 = (v3582 * v3603);
                float v3607 = (v3601 - v3606);
                float v3608 = (v3580 * v3603);
                float v3609 = (v3569 ? v3560 : v3558);
                float v3610 = (v3567 ? v3559 : v3609);
                float v3611 = (v3569 ? v3558 : v3559);
                float v3612 = (v3567 ? v3560 : v3611);
                float v3613 = (v3572 ? v3612 : v3610);
                float v3614 = (v3572 ? v3610 : v3612);
                float v3615 = (v3569 ? v3559 : v3560);
                float v3616 = (v3567 ? v3558 : v3615);
                float v3617 = (v3581 * v3616);
                float v3618 = (v3613 - v3617);
                float v3619 = (v3582 * v3616);
                float v3620 = (v3614 - v3619);
                float v3621 = (v3580 * v3616);
                float v3622 = (v3618 * v3607);
                float v3623 = (v3620 * v3605);
                float v3624 = (v3622 - v3623);
                float v3625 = (v3592 * v3620);
                float v3626 = (v3594 * v3618);
                float v3627 = (v3625 - v3626);
                float v3628 = (v3605 * v3594);
                float v3629 = (v3607 * v3592);
                float v3630 = (v3628 - v3629);
                bool v3631 = (v3624 < 0.0f);
                bool v3632 = (v3627 < 0.0f);
                bool v3633 = (v3630 < 0.0f);
                bool v3634 = (v3631 || v3632);
                bool v3635 = (v3634 || v3633);
                bool v3636 = (v3624 > 0.0f);
                bool v3637 = (v3627 > 0.0f);
                bool v3638 = (v3630 > 0.0f);
                bool v3639 = (v3636 || v3637);
                bool v3640 = (v3639 || v3638);
                bool v3641 = (v3635 && v3640);
                bool v3642 = (v3641 != true);
                float v3643 = (v3627 + v3630);
                float v3644 = (v3624 + v3643);
                float v3645 = (v3624 * v3595);
                float v3646 = (v3627 * v3608);
                float v3647 = (v3645 + v3646);
                float v3648 = (v3630 * v3621);
                float v3649 = (v3647 + v3648);
                bool v3650 = (v3644 > 0.0f);
                bool v3651 = (v3649 >= 0.0f);
                bool v3652 = (v3650 && v3651);
                bool v3653 = (v3644 < 0.0f);
                bool v3654 = (v3649 <= 0.0f);
                bool v3655 = (v3653 && v3654);
                bool v3656 = (v3652 || v3655);
                bool v3657 = (v3642 && v3656);
                float v3658 = (v3657 ? v3649 : asfloat(0x7f800000u));
                v3659 = asuint(v3658);
                float v3660 = (v3657 ? v3644 : 1.0f);
                v3661 = asuint(v3660);
                float v3662 = (v3657 ? v3627 : 0.0f);
                v3663 = asuint(v3662);
                float v3664 = (v3657 ? v3630 : 0.0f);
                v3665 = asuint(v3664);
                v4008 = v3659;
                v4009 = v3661;
                v4010 = v3663;
                v4011 = v3665;
                _pc = 4007u;
            }
            if (_pc == 3677u) {
                uint v3678 = (v3500 + 16u);
                float4 v3679 = asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load4(v3678));
                float v3680 = v3679.x;
                uint v3681 = asuint(v3680);
                float v3682 = v3679.y;
                uint v3683 = asuint(v3682);
                float v3684 = v3679.z;
                uint v3685 = asuint(v3684);
                float v3686 = v3679.w;
                uint v3687 = asuint(v3686);
                uint v3688 = (v3500 + 32u);
                float4 v3689 = asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load4(v3688));
                float v3690 = v3689.x;
                uint v3691 = asuint(v3690);
                float v3692 = v3689.y;
                uint v3693 = asuint(v3692);
                float v3694 = v3689.z;
                uint v3695 = asuint(v3694);
                float v3696 = v3689.w;
                uint v3697 = asuint(v3696);
                uint v3698 = (v3500 + 48u);
                float4 v3699 = asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load4(v3698));
                float v3700 = v3699.x;
                uint v3701 = asuint(v3700);
                float v3702 = v3699.y;
                uint v3703 = asuint(v3702);
                float v3704 = v3699.z;
                uint v3705 = asuint(v3704);
                float v3706 = v3699.w;
                uint v3707 = asuint(v3706);
                v3708 = f16tof32(v3681);
                uint v3709 = (v3681 >> 16u);
                v3710 = f16tof32(v3709);
                v3711 = f16tof32(v3683);
                uint v3712 = (v3683 >> 16u);
                v3713 = f16tof32(v3712);
                v3714 = f16tof32(v3685);
                uint v3715 = (v3685 >> 16u);
                v3716 = f16tof32(v3715);
                v3717 = f16tof32(v3687);
                uint v3718 = (v3687 >> 16u);
                v3719 = f16tof32(v3718);
                v3720 = f16tof32(v3691);
                uint v3721 = (v3691 >> 16u);
                v3722 = f16tof32(v3721);
                v3723 = f16tof32(v3693);
                uint v3724 = (v3693 >> 16u);
                v3725 = f16tof32(v3724);
                v3726 = f16tof32(v3695);
                uint v3727 = (v3695 >> 16u);
                v3728 = f16tof32(v3727);
                v3729 = f16tof32(v3697);
                uint v3730 = (v3697 >> 16u);
                v3731 = f16tof32(v3730);
                v3732 = f16tof32(v3701);
                uint v3733 = (v3701 >> 16u);
                v3734 = f16tof32(v3733);
                v3735 = f16tof32(v3703);
                uint v3736 = (v3703 >> 16u);
                v3737 = f16tof32(v3736);
                v3738 = f16tof32(v3705);
                uint v3739 = (v3705 >> 16u);
                v3740 = f16tof32(v3739);
                v3741 = f16tof32(v3707);
                uint v3742 = (v3707 >> 16u);
                v3743 = f16tof32(v3742);
                v3810 = v3494;
                v3811 = v3708;
                v3812 = v3710;
                v3813 = v3711;
                v3814 = v3713;
                v3815 = v3714;
                v3816 = v3716;
                v3817 = v3717;
                v3818 = v3719;
                v3819 = v3720;
                v3820 = v3722;
                v3821 = v3723;
                v3822 = v3725;
                v3823 = v3726;
                v3824 = v3728;
                v3825 = v3729;
                v3826 = v3731;
                v3827 = v3732;
                v3828 = v3734;
                v3829 = v3735;
                v3830 = v3737;
                v3831 = v3738;
                v3832 = v3740;
                v3833 = v3741;
                v3834 = v3743;
                _pc = 3809u;
            }
            if (_pc == 3744u) {
                uint v3745 = (v3500 + 16u);
                float4 v3746 = asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load4(v3745));
                v3747 = v3746.x;
                v3748 = v3746.y;
                v3749 = v3746.z;
                v3750 = v3746.w;
                uint v3751 = (v3500 + 32u);
                float4 v3752 = asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load4(v3751));
                v3753 = v3752.x;
                v3754 = v3752.y;
                v3755 = v3752.z;
                v3756 = v3752.w;
                uint v3757 = (v3500 + 48u);
                float4 v3758 = asfloat(heap_rwbab(NonUniformResourceIndex(v3496)).Load4(v3757));
                v3759 = v3758.x;
                v3760 = v3758.y;
                v3761 = v3758.z;
                v3762 = v3758.w;
                v3763 = (v3473 + 64u);
                bool v3764 = (v3763 < v3473);
                uint v3765 = (v3764 ? 1u : 0u);
                uint v3766 = (v3475 + v3765);
                uint v3767 = (v3763 >> 16u);
                uint v3768 = (v3766 & 255u);
                uint v3769 = (v3768 << 16u);
                uint v3770 = (v3767 | v3769);
                v3771 = min(v3770, 2097151u);
                uint v3772 = (v3771 << 3u);
                float4 v3773 = float4(asfloat(g_srv_t254.Load2(v3772)), 0.0f, 0.0f);
                float v3774 = v3773.x;
                float v3775 = v3773.y;
                uint v3776 = asuint(v3774);
                v3777 = asuint(v3775);
                v3778 = (v3776 & 2147483647u);
                bool v3779 = (v3778 == 0u);
                if (v3779) {
                    _pc = 3780u;
                } else {
                    _pc = 3784u;
                }
            }
            if (_pc == 3780u) {
                uint v3781 = (v3771 % 4095u);
                uint v3782 = (v3781 + 1u);
                uint v3783 = (v3782 << 2u);
                g_uav_u253.Store(v3783, v3771);
                _pc = 3784u;
            }
            if (_pc == 3784u) {
                v3785 = (v3778 != 0u);
                uint v3786 = (v29 + v3778);
                v3787 = min(v3786, 2097151u);
                uint v3790 = (v3763 & 65535u);
                uint v3791 = (v3777 + v3790);
                float4 v3792 = asfloat(heap_rwbab(NonUniformResourceIndex(v3787)).Load4(v3791));
                v3793 = v3792.x;
                v3794 = v3792.y;
                v3795 = v3792.z;
                v3796 = v3792.w;
                uint v3797 = (v3791 + 16u);
                float4 v3798 = asfloat(heap_rwbab(NonUniformResourceIndex(v3787)).Load4(v3797));
                v3799 = v3798.x;
                v3800 = v3798.y;
                v3801 = v3798.z;
                v3802 = v3798.w;
                uint v3803 = (v3791 + 32u);
                float4 v3804 = asfloat(heap_rwbab(NonUniformResourceIndex(v3787)).Load4(v3803));
                v3805 = v3804.x;
                v3806 = v3804.y;
                v3807 = v3804.z;
                v3808 = v3804.w;
                v3810 = v3785;
                v3811 = v3747;
                v3812 = v3748;
                v3813 = v3749;
                v3814 = v3750;
                v3815 = v3753;
                v3816 = v3754;
                v3817 = v3755;
                v3818 = v3756;
                v3819 = v3759;
                v3820 = v3760;
                v3821 = v3761;
                v3822 = v3762;
                v3823 = v3793;
                v3824 = v3794;
                v3825 = v3795;
                v3826 = v3796;
                v3827 = v3799;
                v3828 = v3800;
                v3829 = v3801;
                v3830 = v3802;
                v3831 = v3805;
                v3832 = v3806;
                v3833 = v3807;
                v3834 = v3808;
                _pc = 3809u;
            }
            if (_pc == 3809u) {
                bool v3835 = (v3494 && v3810);
                float v3836 = max(v3442, asfloat(0xff7fffffu));
                float v3837 = min(v3836, asfloat(0x7f7fffffu));
                float v3838 = max(v3450, asfloat(0xff7fffffu));
                float v3839 = min(v3838, asfloat(0x7f7fffffu));
                float v3840 = max(v3453, asfloat(0xff7fffffu));
                float v3841 = min(v3840, asfloat(0x7f7fffffu));
                float v3842 = (v3811 - v3459);
                float v3843 = (v3842 * v3837);
                float v3844 = (v3814 - v3459);
                float v3845 = (v3844 * v3837);
                float v3846 = min(v3843, v3845);
                float v3847 = max(v3843, v3845);
                float v3848 = (v3812 - v3460);
                float v3849 = (v3848 * v3839);
                float v3850 = (v3815 - v3460);
                float v3851 = (v3850 * v3839);
                float v3852 = min(v3849, v3851);
                float v3853 = max(v3849, v3851);
                float v3854 = (v3813 - v3461);
                float v3855 = (v3854 * v3841);
                float v3856 = (v3816 - v3461);
                float v3857 = (v3856 * v3841);
                float v3858 = min(v3855, v3857);
                float v3859 = max(v3855, v3857);
                float v3860 = max(v3846, v3852);
                float v3861 = max(v3860, v3858);
                float v3862 = min(v3847, v3853);
                float v3863 = min(v3862, v3859);
                float v3864 = max(v3861, 0.0f);
                bool v3865 = (v3863 >= v3864);
                bool v3866 = (v3861 < v3458);
                uint v3867 = asuint(v3811);
                uint v3868 = (v3867 & 2147483647u);
                bool v3869 = (v3868 > 2139095040u);
                bool v3870 = (v3869 != true);
                bool v3871 = (v3865 && v3866);
                bool v3872 = (v3871 && v3870);
                bool v3873 = (v3669 != 4294967295u);
                bool v3874 = (v3872 && v3873);
                bool v3875 = (v3874 && v3494);
                uint v3876 = (v3875 ? v3669 : 4294967295u);
                float v3877 = (v3875 ? v3861 : asfloat(0x7f800000u));
                float v3878 = (v3817 - v3459);
                float v3879 = (v3878 * v3837);
                float v3880 = (v3820 - v3459);
                float v3881 = (v3880 * v3837);
                float v3882 = min(v3879, v3881);
                float v3883 = max(v3879, v3881);
                float v3884 = (v3818 - v3460);
                float v3885 = (v3884 * v3839);
                float v3886 = (v3821 - v3460);
                float v3887 = (v3886 * v3839);
                float v3888 = min(v3885, v3887);
                float v3889 = max(v3885, v3887);
                float v3890 = (v3819 - v3461);
                float v3891 = (v3890 * v3841);
                float v3892 = (v3822 - v3461);
                float v3893 = (v3892 * v3841);
                float v3894 = min(v3891, v3893);
                float v3895 = max(v3891, v3893);
                float v3896 = max(v3882, v3888);
                float v3897 = max(v3896, v3894);
                float v3898 = min(v3883, v3889);
                float v3899 = min(v3898, v3895);
                float v3900 = max(v3897, 0.0f);
                bool v3901 = (v3899 >= v3900);
                bool v3902 = (v3897 < v3458);
                uint v3903 = asuint(v3817);
                uint v3904 = (v3903 & 2147483647u);
                bool v3905 = (v3904 > 2139095040u);
                bool v3906 = (v3905 != true);
                bool v3907 = (v3901 && v3902);
                bool v3908 = (v3907 && v3906);
                bool v3909 = (v3671 != 4294967295u);
                bool v3910 = (v3908 && v3909);
                bool v3911 = (v3910 && v3494);
                uint v3912 = (v3911 ? v3671 : 4294967295u);
                float v3913 = (v3911 ? v3897 : asfloat(0x7f800000u));
                float v3914 = (v3823 - v3459);
                float v3915 = (v3914 * v3837);
                float v3916 = (v3826 - v3459);
                float v3917 = (v3916 * v3837);
                float v3918 = min(v3915, v3917);
                float v3919 = max(v3915, v3917);
                float v3920 = (v3824 - v3460);
                float v3921 = (v3920 * v3839);
                float v3922 = (v3827 - v3460);
                float v3923 = (v3922 * v3839);
                float v3924 = min(v3921, v3923);
                float v3925 = max(v3921, v3923);
                float v3926 = (v3825 - v3461);
                float v3927 = (v3926 * v3841);
                float v3928 = (v3828 - v3461);
                float v3929 = (v3928 * v3841);
                float v3930 = min(v3927, v3929);
                float v3931 = max(v3927, v3929);
                float v3932 = max(v3918, v3924);
                float v3933 = max(v3932, v3930);
                float v3934 = min(v3919, v3925);
                float v3935 = min(v3934, v3931);
                float v3936 = max(v3933, 0.0f);
                bool v3937 = (v3935 >= v3936);
                bool v3938 = (v3933 < v3458);
                uint v3939 = asuint(v3823);
                uint v3940 = (v3939 & 2147483647u);
                bool v3941 = (v3940 > 2139095040u);
                bool v3942 = (v3941 != true);
                bool v3943 = (v3937 && v3938);
                bool v3944 = (v3943 && v3942);
                bool v3945 = (v3673 != 4294967295u);
                bool v3946 = (v3944 && v3945);
                bool v3947 = (v3946 && v3835);
                uint v3948 = (v3947 ? v3673 : 4294967295u);
                float v3949 = (v3947 ? v3933 : asfloat(0x7f800000u));
                float v3950 = (v3829 - v3459);
                float v3951 = (v3950 * v3837);
                float v3952 = (v3832 - v3459);
                float v3953 = (v3952 * v3837);
                float v3954 = min(v3951, v3953);
                float v3955 = max(v3951, v3953);
                float v3956 = (v3830 - v3460);
                float v3957 = (v3956 * v3839);
                float v3958 = (v3833 - v3460);
                float v3959 = (v3958 * v3839);
                float v3960 = min(v3957, v3959);
                float v3961 = max(v3957, v3959);
                float v3962 = (v3831 - v3461);
                float v3963 = (v3962 * v3841);
                float v3964 = (v3834 - v3461);
                float v3965 = (v3964 * v3841);
                float v3966 = min(v3963, v3965);
                float v3967 = max(v3963, v3965);
                float v3968 = max(v3954, v3960);
                float v3969 = max(v3968, v3966);
                float v3970 = min(v3955, v3961);
                float v3971 = min(v3970, v3967);
                float v3972 = max(v3969, 0.0f);
                bool v3973 = (v3971 >= v3972);
                bool v3974 = (v3969 < v3458);
                uint v3975 = asuint(v3829);
                uint v3976 = (v3975 & 2147483647u);
                bool v3977 = (v3976 > 2139095040u);
                bool v3978 = (v3977 != true);
                bool v3979 = (v3973 && v3974);
                bool v3980 = (v3979 && v3978);
                bool v3981 = (v3675 != 4294967295u);
                bool v3982 = (v3980 && v3981);
                bool v3983 = (v3982 && v3835);
                uint v3984 = (v3983 ? v3675 : 4294967295u);
                float v3985 = (v3983 ? v3969 : asfloat(0x7f800000u));
                bool v3986 = (v3913 < v3877);
                float v3987 = (v3986 ? v3913 : v3877);
                float v3988 = (v3986 ? v3877 : v3913);
                uint v3989 = (v3986 ? v3912 : v3876);
                uint v3990 = (v3986 ? v3876 : v3912);
                bool v3991 = (v3985 < v3949);
                float v3992 = (v3991 ? v3985 : v3949);
                float v3993 = (v3991 ? v3949 : v3985);
                uint v3994 = (v3991 ? v3984 : v3948);
                uint v3995 = (v3991 ? v3948 : v3984);
                bool v3996 = (v3992 < v3987);
                float v3997 = (v3996 ? v3987 : v3992);
                v3998 = (v3996 ? v3994 : v3989);
                uint v3999 = (v3996 ? v3989 : v3994);
                bool v4000 = (v3993 < v3988);
                float v4001 = (v4000 ? v3993 : v3988);
                uint v4002 = (v4000 ? v3995 : v3990);
                v4003 = (v4000 ? v3990 : v3995);
                bool v4004 = (v3997 < v4001);
                v4005 = (v4004 ? v3999 : v4002);
                v4006 = (v4004 ? v4002 : v3999);
                v4008 = v3998;
                v4009 = v4005;
                v4010 = v4006;
                v4011 = v4003;
                _pc = 4007u;
            }
            if (_pc == 4007u) {
                v4012 = (7u & v3423);
                bool v4013 = (4u != v3451);
                if (v4013) {
                    _pc = 4015u;
                } else {
                    v4075 = v3134;
                    v4076 = v3437;
                    v4077 = v3434;
                    v4078 = v3148;
                    v4079 = v3149;
                    v4080 = v3150;
                    v4081 = v3151;
                    v4082 = v3435;
                    v4083 = v3436;
                    v4084 = v3431;
                    v4085 = v3432;
                    v4086 = v3433;
                    _pc = 4074u;
                }
            }
            if (_pc == 4015u) {
                uint v4016 = (v3423 >> 3u);
                uint64_t v4017 = (v3444 << 8ull);
                uint v4018 = uint(v4017);
                uint64_t v4019 = (v4017 >> 32ull);
                uint v4020 = uint(v4019);
                uint64_t v4021 = uint64_t(v4016);
                uint64_t v4022 = (v4021 << 6ull);
                uint v4023 = uint(v4022);
                uint64_t v4024 = (v4022 >> 32ull);
                uint v4025 = uint(v4024);
                uint v4026 = (v4018 + v4023);
                bool v4027 = (v4026 < v4018);
                uint v4028 = (v4020 + v4025);
                uint v4029 = (v4027 ? 1u : 0u);
                uint v4030 = (v4028 + v4029);
                v4031 = (6u == v4012);
                v4032 = (48u | v4026);
                v4033 = (v4031 ? v238 : v3431);
                v4034 = (v4031 ? v249 : v3432);
                uint v4035 = (v4032 >> 16u);
                uint v4036 = (v4030 & 255u);
                uint v4037 = (v4036 << 16u);
                uint v4038 = (v4035 | v4037);
                v4039 = min(v4038, 2097151u);
                uint v4040 = (v4039 << 3u);
                float4 v4041 = float4(asfloat(g_srv_t254.Load2(v4040)), 0.0f, 0.0f);
                float v4042 = v4041.x;
                float v4043 = v4041.y;
                uint v4044 = asuint(v4042);
                v4045 = asuint(v4043);
                v4046 = (v4044 & 2147483647u);
                bool v4047 = (v4046 == 0u);
                if (v4047) {
                    _pc = 4048u;
                } else {
                    _pc = 4052u;
                }
            }
            if (_pc == 4048u) {
                uint v4049 = (v4039 % 4095u);
                uint v4050 = (v4049 + 1u);
                uint v4051 = (v4050 << 2u);
                g_uav_u253.Store(v4051, v4039);
                _pc = 4052u;
            }
            if (_pc == 4052u) {
                uint v4053 = (v29 + v4046);
                v4054 = min(v4053, 2097151u);
                uint v4057 = (v4032 & 65535u);
                uint v4058 = (v4045 + v4057);
                float4 v4059 = asfloat(heap_rwbab(NonUniformResourceIndex(v4054)).Load4(v4058));
                float v4060 = v4059.x;
                v4061 = asuint(v4060);
                float v4062 = v4059.y;
                v4063 = asuint(v4062);
                float v4064 = v4059.z;
                v4065 = asuint(v4064);
                float v4066 = v4059.w;
                v4067 = asuint(v4066);
                v4068 = (v4031 ? v254 : v3433);
                v4069 = (v4031 ? v3083 : v3434);
                v4070 = (v4031 ? v3085 : v3435);
                v4071 = (v4031 ? v3087 : v3436);
                v4072 = (v4031 ? v3423 : v3437);
                v4073 = (v4031 ? v3134 : v3423);
                v4075 = v4073;
                v4076 = v4072;
                v4077 = v4069;
                v4078 = v4061;
                v4079 = v4063;
                v4080 = v4065;
                v4081 = v4067;
                v4082 = v4070;
                v4083 = v4071;
                v4084 = v4033;
                v4085 = v4034;
                v4086 = v4068;
                _pc = 4074u;
            }
            if (_pc == 4074u) {
                bool v4087 = (v3168 < v3167);
                v4088 = (v4087 ? v3168 : v3167);
                bool v4089 = (v4088 < v3166);
                v4090 = (v4089 ? v4088 : v3166);
                bool v4091 = (4294967295u != v4090);
                if (v4091) {
                    _pc = 4093u;
                } else {
                    v4129 = v3419;
                    _pc = 4128u;
                }
            }
            if (_pc == 4093u) {
                bool v4094 = (v3168 > v3167);
                v4095 = (v4094 ? v3168 : v3167);
                bool v4096 = (v4095 < v3166);
                uint v4097 = (v4096 ? v4095 : v3166);
                bool v4098 = (v4088 > v4097);
                v4099 = (v4098 ? v4088 : v4097);
                bool v4100 = (4294967295u != v4099);
                if (v4100) {
                    _pc = 4102u;
                } else {
                    v4122 = v3419;
                    _pc = 4121u;
                }
            }
            if (_pc == 4102u) {
                bool v4103 = (v4095 > v3166);
                uint v4104 = (v4103 ? v4095 : v3166);
                bool v4105 = (4294967295u != v4104);
                uint v4106 = (128u + v3419);
                v4107 = (v4105 ? v4106 : v3419);
                uint v4108 = (v4104 & 536870911u);
                v4109 = (v4105 ? v4108 : v4104);
                uint v4110 = (2044u & v4107);
                v4111 = (v4105 ? v4110 : v3167);
                if (v4105) {
                    _pc = 4112u;
                } else {
                    _pc = 4115u;
                }
            }
            if (_pc == 4112u) {
                uint v4113 = (v4111 >> 2u);
                uint v4114 = v4113;
                lds[v4114] = v4109;
                _pc = 4115u;
            }
            if (_pc == 4115u) {
                v4116 = (128u + v4107);
                uint v4117 = (v4099 & 536870911u);
                uint v4118 = (2044u & v4116);
                uint v4119 = (v4118 >> 2u);
                uint v4120 = v4119;
                lds[v4120] = v4117;
                v4122 = v4116;
                _pc = 4121u;
            }
            if (_pc == 4121u) {
                v4123 = (128u + v4122);
                uint v4124 = (v4090 & 536870911u);
                uint v4125 = (2044u & v4123);
                uint v4126 = (v4125 >> 2u);
                uint v4127 = v4126;
                lds[v4127] = v4124;
                v4129 = v4123;
                _pc = 4128u;
            }
            if (_pc == 4128u) {
                bool v4130 = (6u == v3451);
                if (v4130) {
                    _pc = 4132u;
                } else {
                    v4537 = v4077;
                    v4538 = v4082;
                    v4539 = v4083;
                    v4540 = v4084;
                    v4541 = v4085;
                    v4542 = v4086;
                    v4543 = v4129;
                    v4544 = v3158;
                    v4545 = v3420;
                    v4546 = v3430;
                    v4547 = v3422;
                    v4548 = v3423;
                    v4549 = v4012;
                    _pc = 4536u;
                }
            }
            if (_pc == 4132u) {
                uint v4133 = (3657433088u & v4078);
                v4134 = (7u != v4012);
                v4135 = (0u != v4133);
                bool v4136 = (v4135 != true);
                bool v4137 = (v4134 ? v4136 : true);
                if (v4137) {
                    v4523 = v4077;
                    v4524 = v4082;
                    v4525 = v4083;
                    v4526 = v4084;
                    v4527 = v4085;
                    v4528 = v4086;
                    v4529 = v4129;
                    v4530 = v3158;
                    v4531 = v3420;
                    v4532 = v3430;
                    v4533 = 8u;
                    v4534 = v3422;
                    v4535 = 4294967295u;
                    _pc = 4522u;
                } else {
                    _pc = 4138u;
                }
            }
            if (_pc == 4138u) {
                uint v4139 = (v3423 >> 3u);
                v4140 = (1073741823u & v4080);
                uint64_t v4141 = uint64_t(v4139);
                uint64_t v4142 = (v4141 << 6ull);
                uint v4143 = uint(v4142);
                uint64_t v4144 = (v4142 >> 32ull);
                uint v4145 = uint(v4144);
                v4146 = (v4143 + v3088);
                bool v4147 = (v4146 < v4143);
                uint v4148 = (v4129 << 13u);
                bool v4149 = (v4135 && v4147);
                bool v4150 = (v4134 && v4149);
                uint v4151 = (v3099 + v4145);
                uint v4152 = (v4150 ? 1u : 0u);
                v4153 = (v4151 + v4152);
                v4154 = (1073741823u != v4140);
                uint v4155 = (v4148 & 4293918720u);
                v4156 = (v4155 | v4129);
                v4157 = (v4146 + 64u);
                bool v4158 = (v4157 < v4146);
                uint v4159 = (v4158 ? 1u : 0u);
                uint v4160 = (v4153 + v4159);
                uint v4161 = (v4157 >> 16u);
                uint v4162 = (v4160 & 255u);
                uint v4163 = (v4162 << 16u);
                uint v4164 = (v4161 | v4163);
                v4165 = min(v4164, 2097151u);
                uint v4166 = (v4165 << 3u);
                float4 v4167 = float4(asfloat(g_srv_t254.Load2(v4166)), 0.0f, 0.0f);
                float v4168 = v4167.x;
                float v4169 = v4167.y;
                uint v4170 = asuint(v4168);
                v4171 = asuint(v4169);
                v4172 = (v4170 & 2147483647u);
                bool v4173 = (v4172 == 0u);
                if (v4173) {
                    _pc = 4174u;
                } else {
                    _pc = 4178u;
                }
            }
            if (_pc == 4174u) {
                uint v4175 = (v4165 % 4095u);
                uint v4176 = (v4175 + 1u);
                uint v4177 = (v4176 << 2u);
                g_uav_u253.Store(v4177, v4165);
                _pc = 4178u;
            }
            if (_pc == 4178u) {
                uint v4179 = (v29 + v4172);
                v4180 = min(v4179, 2097151u);
                uint v4183 = (v4157 & 65535u);
                uint v4184 = (v4171 + v4183);
                float4 v4185 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4180)).Load3(v4184)), 0.0f);
                v4186 = v4185.x;
                v4187 = v4185.y;
                v4188 = v4185.z;
                bool v4189 = (v4135 && v4154);
                bool v4190 = (v4134 && v4189);
                v4191 = (v4190 ? v4140 : 4294967295u);
                bool v4192 = (int(4294967295u) < int(v4080));
                if (v4192) {
                    _pc = 4194u;
                } else {
                    v4478 = v4077;
                    v4479 = v4082;
                    v4480 = v4083;
                    v4481 = v4084;
                    v4482 = v4085;
                    v4483 = v4086;
                    _pc = 4477u;
                }
            }
            if (_pc == 4194u) {
                v4195 = (v4146 + 76u);
                bool v4196 = (v4195 < v4146);
                uint v4197 = (v4196 ? 1u : 0u);
                uint v4198 = (v4153 + v4197);
                uint v4199 = (v4195 >> 16u);
                uint v4200 = (v4198 & 255u);
                uint v4201 = (v4200 << 16u);
                uint v4202 = (v4199 | v4201);
                v4203 = min(v4202, 2097151u);
                uint v4204 = (v4203 << 3u);
                float4 v4205 = float4(asfloat(g_srv_t254.Load2(v4204)), 0.0f, 0.0f);
                float v4206 = v4205.x;
                float v4207 = v4205.y;
                uint v4208 = asuint(v4206);
                v4209 = asuint(v4207);
                v4210 = (v4208 & 2147483647u);
                bool v4211 = (v4210 == 0u);
                if (v4211) {
                    _pc = 4212u;
                } else {
                    _pc = 4216u;
                }
            }
            if (_pc == 4212u) {
                uint v4213 = (v4203 % 4095u);
                uint v4214 = (v4213 + 1u);
                uint v4215 = (v4214 << 2u);
                g_uav_u253.Store(v4215, v4203);
                _pc = 4216u;
            }
            if (_pc == 4216u) {
                uint v4217 = (v29 + v4210);
                v4218 = min(v4217, 2097151u);
                uint v4221 = (v4195 & 65535u);
                uint v4222 = (v4209 + v4221);
                float4 v4223 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4218)).Load(v4222)), 0.0f, 0.0f, 0.0f);
                v4224 = v4223.x;
                v4225 = (v4146 + 80u);
                bool v4226 = (v4225 < v4146);
                uint v4227 = (v4226 ? 1u : 0u);
                uint v4228 = (v4153 + v4227);
                uint v4229 = (v4225 >> 16u);
                uint v4230 = (v4228 & 255u);
                uint v4231 = (v4230 << 16u);
                uint v4232 = (v4229 | v4231);
                v4233 = min(v4232, 2097151u);
                uint v4234 = (v4233 << 3u);
                float4 v4235 = float4(asfloat(g_srv_t254.Load2(v4234)), 0.0f, 0.0f);
                float v4236 = v4235.x;
                float v4237 = v4235.y;
                uint v4238 = asuint(v4236);
                v4239 = asuint(v4237);
                v4240 = (v4238 & 2147483647u);
                bool v4241 = (v4240 == 0u);
                if (v4241) {
                    _pc = 4242u;
                } else {
                    _pc = 4246u;
                }
            }
            if (_pc == 4242u) {
                uint v4243 = (v4233 % 4095u);
                uint v4244 = (v4243 + 1u);
                uint v4245 = (v4244 << 2u);
                g_uav_u253.Store(v4245, v4233);
                _pc = 4246u;
            }
            if (_pc == 4246u) {
                uint v4247 = (v29 + v4240);
                v4248 = min(v4247, 2097151u);
                uint v4251 = (v4225 & 65535u);
                uint v4252 = (v4239 + v4251);
                float4 v4253 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4248)).Load(v4252)), 0.0f, 0.0f, 0.0f);
                v4254 = v4253.x;
                v4255 = (v4146 + 84u);
                bool v4256 = (v4255 < v4146);
                uint v4257 = (v4256 ? 1u : 0u);
                uint v4258 = (v4153 + v4257);
                uint v4259 = (v4255 >> 16u);
                uint v4260 = (v4258 & 255u);
                uint v4261 = (v4260 << 16u);
                uint v4262 = (v4259 | v4261);
                v4263 = min(v4262, 2097151u);
                uint v4264 = (v4263 << 3u);
                float4 v4265 = float4(asfloat(g_srv_t254.Load2(v4264)), 0.0f, 0.0f);
                float v4266 = v4265.x;
                float v4267 = v4265.y;
                uint v4268 = asuint(v4266);
                v4269 = asuint(v4267);
                v4270 = (v4268 & 2147483647u);
                bool v4271 = (v4270 == 0u);
                if (v4271) {
                    _pc = 4272u;
                } else {
                    _pc = 4276u;
                }
            }
            if (_pc == 4272u) {
                uint v4273 = (v4263 % 4095u);
                uint v4274 = (v4273 + 1u);
                uint v4275 = (v4274 << 2u);
                g_uav_u253.Store(v4275, v4263);
                _pc = 4276u;
            }
            if (_pc == 4276u) {
                uint v4277 = (v29 + v4270);
                v4278 = min(v4277, 2097151u);
                uint v4281 = (v4255 & 65535u);
                uint v4282 = (v4269 + v4281);
                float4 v4283 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4278)).Load(v4282)), 0.0f, 0.0f, 0.0f);
                v4284 = v4283.x;
                v4285 = (v4146 + 88u);
                bool v4286 = (v4285 < v4146);
                uint v4287 = (v4286 ? 1u : 0u);
                uint v4288 = (v4153 + v4287);
                uint v4289 = (v4285 >> 16u);
                uint v4290 = (v4288 & 255u);
                uint v4291 = (v4290 << 16u);
                uint v4292 = (v4289 | v4291);
                v4293 = min(v4292, 2097151u);
                uint v4294 = (v4293 << 3u);
                float4 v4295 = float4(asfloat(g_srv_t254.Load2(v4294)), 0.0f, 0.0f);
                float v4296 = v4295.x;
                float v4297 = v4295.y;
                uint v4298 = asuint(v4296);
                v4299 = asuint(v4297);
                v4300 = (v4298 & 2147483647u);
                bool v4301 = (v4300 == 0u);
                if (v4301) {
                    _pc = 4302u;
                } else {
                    _pc = 4306u;
                }
            }
            if (_pc == 4302u) {
                uint v4303 = (v4293 % 4095u);
                uint v4304 = (v4303 + 1u);
                uint v4305 = (v4304 << 2u);
                g_uav_u253.Store(v4305, v4293);
                _pc = 4306u;
            }
            if (_pc == 4306u) {
                uint v4307 = (v29 + v4300);
                v4308 = min(v4307, 2097151u);
                uint v4311 = (v4285 & 65535u);
                uint v4312 = (v4299 + v4311);
                float4 v4313 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4308)).Load(v4312)), 0.0f, 0.0f, 0.0f);
                v4314 = v4313.x;
                v4315 = (v4146 + 92u);
                bool v4316 = (v4315 < v4146);
                uint v4317 = (v4316 ? 1u : 0u);
                uint v4318 = (v4153 + v4317);
                uint v4319 = (v4315 >> 16u);
                uint v4320 = (v4318 & 255u);
                uint v4321 = (v4320 << 16u);
                uint v4322 = (v4319 | v4321);
                v4323 = min(v4322, 2097151u);
                uint v4324 = (v4323 << 3u);
                float4 v4325 = float4(asfloat(g_srv_t254.Load2(v4324)), 0.0f, 0.0f);
                float v4326 = v4325.x;
                float v4327 = v4325.y;
                uint v4328 = asuint(v4326);
                v4329 = asuint(v4327);
                v4330 = (v4328 & 2147483647u);
                bool v4331 = (v4330 == 0u);
                if (v4331) {
                    _pc = 4332u;
                } else {
                    _pc = 4336u;
                }
            }
            if (_pc == 4332u) {
                uint v4333 = (v4323 % 4095u);
                uint v4334 = (v4333 + 1u);
                uint v4335 = (v4334 << 2u);
                g_uav_u253.Store(v4335, v4323);
                _pc = 4336u;
            }
            if (_pc == 4336u) {
                uint v4337 = (v29 + v4330);
                v4338 = min(v4337, 2097151u);
                uint v4341 = (v4315 & 65535u);
                uint v4342 = (v4329 + v4341);
                float4 v4343 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4338)).Load2(v4342)), 0.0f, 0.0f);
                v4344 = v4343.x;
                v4345 = v4343.y;
                v4346 = (v4146 + 100u);
                bool v4347 = (v4346 < v4146);
                uint v4348 = (v4347 ? 1u : 0u);
                uint v4349 = (v4153 + v4348);
                uint v4350 = (v4346 >> 16u);
                uint v4351 = (v4349 & 255u);
                uint v4352 = (v4351 << 16u);
                uint v4353 = (v4350 | v4352);
                v4354 = min(v4353, 2097151u);
                uint v4355 = (v4354 << 3u);
                float4 v4356 = float4(asfloat(g_srv_t254.Load2(v4355)), 0.0f, 0.0f);
                float v4357 = v4356.x;
                float v4358 = v4356.y;
                uint v4359 = asuint(v4357);
                v4360 = asuint(v4358);
                v4361 = (v4359 & 2147483647u);
                bool v4362 = (v4361 == 0u);
                if (v4362) {
                    _pc = 4363u;
                } else {
                    _pc = 4367u;
                }
            }
            if (_pc == 4363u) {
                uint v4364 = (v4354 % 4095u);
                uint v4365 = (v4364 + 1u);
                uint v4366 = (v4365 << 2u);
                g_uav_u253.Store(v4366, v4354);
                _pc = 4367u;
            }
            if (_pc == 4367u) {
                uint v4368 = (v29 + v4361);
                v4369 = min(v4368, 2097151u);
                uint v4372 = (v4346 & 65535u);
                uint v4373 = (v4360 + v4372);
                float4 v4374 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4369)).Load(v4373)), 0.0f, 0.0f, 0.0f);
                v4375 = v4374.x;
                v4376 = (v4146 + 104u);
                bool v4377 = (v4376 < v4146);
                uint v4378 = (v4377 ? 1u : 0u);
                uint v4379 = (v4153 + v4378);
                uint v4380 = (v4376 >> 16u);
                uint v4381 = (v4379 & 255u);
                uint v4382 = (v4381 << 16u);
                uint v4383 = (v4380 | v4382);
                v4384 = min(v4383, 2097151u);
                uint v4385 = (v4384 << 3u);
                float4 v4386 = float4(asfloat(g_srv_t254.Load2(v4385)), 0.0f, 0.0f);
                float v4387 = v4386.x;
                float v4388 = v4386.y;
                uint v4389 = asuint(v4387);
                v4390 = asuint(v4388);
                v4391 = (v4389 & 2147483647u);
                bool v4392 = (v4391 == 0u);
                if (v4392) {
                    _pc = 4393u;
                } else {
                    _pc = 4397u;
                }
            }
            if (_pc == 4393u) {
                uint v4394 = (v4384 % 4095u);
                uint v4395 = (v4394 + 1u);
                uint v4396 = (v4395 << 2u);
                g_uav_u253.Store(v4396, v4384);
                _pc = 4397u;
            }
            if (_pc == 4397u) {
                uint v4398 = (v29 + v4391);
                v4399 = min(v4398, 2097151u);
                uint v4402 = (v4376 & 65535u);
                uint v4403 = (v4390 + v4402);
                float4 v4404 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4399)).Load(v4403)), 0.0f, 0.0f, 0.0f);
                v4405 = v4404.x;
                v4406 = (v4146 + 108u);
                bool v4407 = (v4406 < v4146);
                uint v4408 = (v4407 ? 1u : 0u);
                uint v4409 = (v4153 + v4408);
                uint v4410 = (v4406 >> 16u);
                uint v4411 = (v4409 & 255u);
                uint v4412 = (v4411 << 16u);
                uint v4413 = (v4410 | v4412);
                v4414 = min(v4413, 2097151u);
                uint v4415 = (v4414 << 3u);
                float4 v4416 = float4(asfloat(g_srv_t254.Load2(v4415)), 0.0f, 0.0f);
                float v4417 = v4416.x;
                float v4418 = v4416.y;
                uint v4419 = asuint(v4417);
                v4420 = asuint(v4418);
                v4421 = (v4419 & 2147483647u);
                bool v4422 = (v4421 == 0u);
                if (v4422) {
                    _pc = 4423u;
                } else {
                    _pc = 4427u;
                }
            }
            if (_pc == 4423u) {
                uint v4424 = (v4414 % 4095u);
                uint v4425 = (v4424 + 1u);
                uint v4426 = (v4425 << 2u);
                g_uav_u253.Store(v4426, v4414);
                _pc = 4427u;
            }
            if (_pc == 4427u) {
                uint v4428 = (v29 + v4421);
                v4429 = min(v4428, 2097151u);
                uint v4432 = (v4406 & 65535u);
                uint v4433 = (v4420 + v4432);
                float4 v4434 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4429)).Load(v4433)), 0.0f, 0.0f, 0.0f);
                float v4435 = v4434.x;
                float v4436 = (v4224 * v3082);
                float v4441 = (v4224 * v233);
                float v4445 = (v4314 * v3082);
                float v4449 = (v4314 * v233);
                float v4452 = (v4375 * v3082);
                float v4456 = (v4375 * v233);
                float v4459 = mad(v4254, v3084, v4436);
                float v4460 = mad(v4344, v3084, v4445);
                float v4461 = mad(v4254, v245, v4441);
                float v4462 = mad(v4344, v245, v4449);
                float v4463 = mad(v4405, v3084, v4452);
                float v4464 = mad(v4405, v245, v4456);
                float v4465 = mad(v4284, v3086, v4459);
                v4466 = asuint(v4465);
                float v4467 = mad(v4345, v3086, v4460);
                v4468 = asuint(v4467);
                float v4469 = mad(v4284, v253, v4461);
                v4470 = asuint(v4469);
                float v4471 = mad(v4435, v3086, v4463);
                v4472 = asuint(v4471);
                float v4473 = mad(v4345, v253, v4462);
                v4474 = asuint(v4473);
                float v4475 = mad(v4435, v253, v4464);
                v4476 = asuint(v4475);
                v4478 = v4466;
                v4479 = v4468;
                v4480 = v4472;
                v4481 = v4470;
                v4482 = v4474;
                v4483 = v4476;
                _pc = 4477u;
            }
            if (_pc == 4477u) {
                float v4484 = asfloat(v4478);
                float v4485 = (v4484 + v4186);
                v4486 = asuint(v4485);
                uint v4487 = (v4079 >> 24u);
                float v4488 = asfloat(v4479);
                float v4489 = (v4488 + v4187);
                v4490 = asuint(v4489);
                float v4491 = asfloat(v4480);
                float v4492 = (v4491 + v4188);
                v4493 = asuint(v4492);
                uint v4494 = (2u & v4487);
                uint v4495 = (4294967293u & v3158);
                uint v4496 = (v4494 | v4495);
                uint v4497 = (v4487 ^ 1u);
                uint v4498 = (v4497 & 3u);
                uint v4499 = (v4498 << 30u);
                uint v4500 = uint(int(v4499) >> int(30u));
                uint v4501 = (1u & v4500);
                uint v4502 = (v4500 << 8u);
                uint v4503 = uint(int(v4502) >> int(8u));
                uint v4504 = (v4501 << 8u);
                uint v4505 = uint(int(v4504) >> int(8u));
                uint v4506 = (v4503 * v4505);
                uint v4507 = (12u & v4487);
                uint v4508 = (v4506 << 8u);
                uint v4509 = uint(int(v4508) >> int(8u));
                uint v4510 = (v4509 & 3u);
                uint v4511 = (v4510 | v4507);
                uint v4512 = (v4511 << 2u);
                uint v4513 = (60u & v4512);
                uint v4514 = (4294967235u & v4496);
                uint v4515 = (v4513 | v4514);
                uint v4516 = (v4079 << 7u);
                uint v4517 = (2147483520u & v4516);
                uint v4518 = (4294967168u & v4517);
                uint v4519 = (127u & v4515);
                v4520 = (v4518 | v4519);
                v4523 = v4486;
                v4524 = v4490;
                v4525 = v4493;
                v4526 = v4481;
                v4527 = v4482;
                v4528 = v4483;
                v4529 = v4156;
                v4530 = v4520;
                v4531 = v4191;
                v4532 = v4081;
                v4533 = v4012;
                v4534 = 0u;
                v4535 = v4191;
                _pc = 4522u;
            }
            if (_pc == 4522u) {
                v4537 = v4523;
                v4538 = v4524;
                v4539 = v4525;
                v4540 = v4526;
                v4541 = v4527;
                v4542 = v4528;
                v4543 = v4529;
                v4544 = v4530;
                v4545 = v4531;
                v4546 = v4532;
                v4547 = v4534;
                v4548 = v4535;
                v4549 = v4533;
                _pc = 4536u;
            }
            if (_pc == 4536u) {
                bool v4550 = (4u > v4549);
                if (v4550) {
                    _pc = 4552u;
                } else {
                    v5022 = v3133;
                    v5023 = v3135;
                    v5024 = v3136;
                    v5025 = v3138;
                    v5026 = v3140;
                    v5027 = v3141;
                    v5028 = v3142;
                    v5029 = v3143;
                    v5030 = v3144;
                    v5031 = v3145;
                    v5032 = v3146;
                    v5033 = v3147;
                    v5034 = v3160;
                    v5035 = v4548;
                    v5036 = v3169;
                    v5037 = v3170;
                    _pc = 5021u;
                }
            }
            if (_pc == 4552u) {
                bool v4553 = (0u == v4549);
                float v4554 = asfloat(v4009);
                v4555 = (1.0f / v4554);
                uint v4556 = (v4078 >> 7u);
                uint v4557 = uint(int(v4544) >> int(2u));
                uint v4558 = (v4557 & 3u);
                uint v4559 = (v4558 << 30u);
                uint v4560 = uint(int(v4559) >> int(30u));
                uint v4561 = (v4553 ? 1u : 0u);
                uint v4562 = uint(int(v4009) >> int(16u));
                uint v4563 = (v4562 << 8u);
                uint v4564 = uint(int(v4563) >> int(8u));
                uint v4565 = (v4560 << 8u);
                uint v4566 = uint(int(v4565) >> int(8u));
                uint v4567 = (v4564 * v4566);
                uint v4568 = (v4561 & v4556);
                float v4569 = asfloat(v4008);
                v4570 = (v4555 * v4569);
                v4575 = asuint(v4570);
                bool v4576 = (int(0u) > int(v4567));
                bool v4577 = (0u != v4568);
                bool v4578 = (0.0f > v4570);
                uint v4579 = (v4577 ? 1u : 4294967295u);
                bool v4580 = (v4570 >= v3458);
                v4581 = (v4579 | v4548);
                bool v4582 = (v4578 || v4580);
                bool v4583 = (v4576 || v4582);
                if (v4583) {
                    v5022 = v3133;
                    v5023 = v3135;
                    v5024 = v3136;
                    v5025 = v3138;
                    v5026 = v3140;
                    v5027 = v3141;
                    v5028 = v3142;
                    v5029 = v3143;
                    v5030 = v3144;
                    v5031 = v3145;
                    v5032 = v3146;
                    v5033 = v3147;
                    v5034 = v3160;
                    v5035 = v4581;
                    v5036 = v3169;
                    v5037 = v3170;
                    _pc = 5021u;
                } else {
                    _pc = 4584u;
                }
            }
            if (_pc == 4584u) {
                uint v4585 = (v4544 >> 4u);
                uint v4586 = (v4585 & 3u);
                float v4587 = asfloat(v4011);
                float v4588 = (v4555 * v4587);
                v4592 = asuint(v4588);
                bool v4593 = (0.0f < v4555);
                uint v4594 = (v4544 >> 1u);
                uint v4595 = (v4594 & 1u);
                uint v4596 = (v4078 & 1u);
                uint v4597 = (v4596 | v4586);
                float v4598 = asfloat(v4010);
                float v4599 = (v4555 * v4598);
                v4603 = asuint(v4599);
                uint v4604 = (v4593 ? 254u : 255u);
                v4605 = (v4595 ^ v4604);
                bool v4606 = (1u != v4597);
                if (v4606) {
                    _pc = 4608u;
                } else {
                    v5005 = v3133;
                    v5006 = v3135;
                    v5007 = v3136;
                    v5008 = v3138;
                    v5009 = v3141;
                    v5010 = v3142;
                    v5011 = v3160;
                    v5012 = v4575;
                    v5013 = v4603;
                    v5014 = v4592;
                    v5015 = v4605;
                    v5016 = v4076;
                    v5017 = v4075;
                    v5018 = v3169;
                    v5019 = v3170;
                    _pc = 5004u;
                }
            }
            if (_pc == 4608u) {
                uint v4609 = (v4076 >> 3u);
                v4610 = (0u != v4075);
                uint64_t v4611 = uint64_t(v4609);
                uint64_t v4612 = (v4611 << 6ull);
                uint v4613 = uint(v4612);
                uint64_t v4614 = (v4612 >> 32ull);
                uint v4615 = uint(v4614);
                v4616 = (v4613 + v3088);
                bool v4617 = (v4616 < v4613);
                uint v4618 = (v3099 + v4615);
                uint v4619 = (v4617 ? 1u : 0u);
                v4620 = (v4618 + v4619);
                v4621 = (0u != v4076);
                v4622 = (52u | v4616);
                uint v4623 = (v4622 >> 16u);
                uint v4624 = (v4620 & 255u);
                v4625 = (v4624 << 16u);
                uint v4626 = (v4623 | v4625);
                v4627 = min(v4626, 2097151u);
                uint v4628 = (v4627 << 3u);
                float4 v4629 = float4(asfloat(g_srv_t254.Load2(v4628)), 0.0f, 0.0f);
                float v4630 = v4629.x;
                float v4631 = v4629.y;
                uint v4632 = asuint(v4630);
                v4633 = asuint(v4631);
                v4634 = (v4632 & 2147483647u);
                bool v4635 = (v4634 == 0u);
                if (v4635) {
                    _pc = 4636u;
                } else {
                    _pc = 4640u;
                }
            }
            if (_pc == 4636u) {
                uint v4637 = (v4627 % 4095u);
                uint v4638 = (v4637 + 1u);
                uint v4639 = (v4638 << 2u);
                g_uav_u253.Store(v4639, v4627);
                _pc = 4640u;
            }
            if (_pc == 4640u) {
                uint v4641 = (v29 + v4634);
                v4642 = min(v4641, 2097151u);
                uint v4645 = (v4622 & 65535u);
                uint v4646 = (v4633 + v4645);
                float4 v4647 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4642)).Load(v4646)), 0.0f, 0.0f, 0.0f);
                float v4648 = v4647.x;
                uint v4649 = asuint(v4648);
                v4650 = (16777215u & v4649);
                bool v4651 = (v4621 != true);
                v4652 = (v4610 ? v4651 : true);
                if (v4652) {
                    v4729 = 0u;
                    v4730 = v3169;
                    v4731 = v3170;
                    _pc = 4728u;
                } else {
                    _pc = 4653u;
                }
            }
            if (_pc == 4653u) {
                v4654 = (60u | v4616);
                v4655 = (v4075 >> 3u);
                uint v4656 = (v4654 >> 16u);
                uint v4657 = (v4656 | v4625);
                v4658 = min(v4657, 2097151u);
                uint v4659 = (v4658 << 3u);
                float4 v4660 = float4(asfloat(g_srv_t254.Load2(v4659)), 0.0f, 0.0f);
                float v4661 = v4660.x;
                float v4662 = v4660.y;
                uint v4663 = asuint(v4661);
                v4664 = asuint(v4662);
                v4665 = (v4663 & 2147483647u);
                bool v4666 = (v4665 == 0u);
                if (v4666) {
                    _pc = 4667u;
                } else {
                    _pc = 4671u;
                }
            }
            if (_pc == 4667u) {
                uint v4668 = (v4658 % 4095u);
                uint v4669 = (v4668 + 1u);
                uint v4670 = (v4669 << 2u);
                g_uav_u253.Store(v4670, v4658);
                _pc = 4671u;
            }
            if (_pc == 4671u) {
                uint v4672 = (v29 + v4665);
                v4673 = min(v4672, 2097151u);
                uint v4676 = (v4654 & 65535u);
                uint v4677 = (v4664 + v4676);
                float4 v4678 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4673)).Load(v4677)), 0.0f, 0.0f, 0.0f);
                float v4679 = v4678.x;
                uint v4680 = asuint(v4679);
                uint64_t v4681 = uint64_t(v4655);
                uint64_t v4682 = (v4681 << 6ull);
                v4683 = uint(v4682);
                uint64_t v4684 = (v4682 >> 32ull);
                v4685 = uint(v4684);
                uint64_t v4686 = uint64_t(v4680);
                uint64_t v4687 = (v4686 << 8ull);
                uint v4688 = uint(v4687);
                uint64_t v4689 = (v4687 >> 32ull);
                uint v4690 = uint(v4689);
                uint v4691 = (v4688 + v4683);
                bool v4692 = (v4691 < v4688);
                bool v4693 = (v4621 && v4692);
                bool v4694 = (v4610 && v4693);
                uint v4695 = (v4690 + v4685);
                uint v4696 = (v4694 ? 1u : 0u);
                uint v4697 = (v4695 + v4696);
                v4698 = (48u | v4691);
                uint v4699 = (v4698 >> 16u);
                uint v4700 = (v4697 & 255u);
                uint v4701 = (v4700 << 16u);
                uint v4702 = (v4699 | v4701);
                v4703 = min(v4702, 2097151u);
                uint v4704 = (v4703 << 3u);
                float4 v4705 = float4(asfloat(g_srv_t254.Load2(v4704)), 0.0f, 0.0f);
                float v4706 = v4705.x;
                float v4707 = v4705.y;
                uint v4708 = asuint(v4706);
                v4709 = asuint(v4707);
                v4710 = (v4708 & 2147483647u);
                bool v4711 = (v4710 == 0u);
                if (v4711) {
                    _pc = 4712u;
                } else {
                    _pc = 4716u;
                }
            }
            if (_pc == 4712u) {
                uint v4713 = (v4703 % 4095u);
                uint v4714 = (v4713 + 1u);
                uint v4715 = (v4714 << 2u);
                g_uav_u253.Store(v4715, v4703);
                _pc = 4716u;
            }
            if (_pc == 4716u) {
                uint v4717 = (v29 + v4710);
                v4718 = min(v4717, 2097151u);
                uint v4721 = (v4698 & 65535u);
                uint v4722 = (v4709 + v4721);
                float4 v4723 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4718)).Load(v4722)), 0.0f, 0.0f, 0.0f);
                float v4724 = v4723.x;
                uint v4725 = asuint(v4724);
                v4726 = (v4725 >> 8u);
                v4729 = v4726;
                v4730 = v4683;
                v4731 = v4685;
                _pc = 4728u;
            }
            if (_pc == 4728u) {
                v4732 = (v4729 + v4650);
                uint v4733 = (v4732 * 116u);
                float4 v4737 = float4(asfloat(heap_bab(v4734).Load(v4733)), 0.0f, 0.0f, 0.0f);
                float v4738 = v4737.x;
                v4739 = asuint(v4738);
                uint v4740 = (4096u & v4739);
                v4741 = (0u == v4740);
                if (v4741) {
                    _pc = 4743u;
                } else {
                    v4978 = v3133;
                    v4979 = v3136;
                    v4980 = v3138;
                    v4981 = v3141;
                    v4982 = v3142;
                    v4983 = v3160;
                    v4984 = v4730;
                    v4985 = v4731;
                    _pc = 4977u;
                }
            }
            if (_pc == 4743u) {
                v4744 = (2048u & v4739);
                v4745 = (0u == v4744);
                if (v4745) {
                    _pc = 4747u;
                } else {
                    v4923 = v4616;
                    v4924 = v4739;
                    v4925 = v4620;
                    v4926 = v4744;
                    v4927 = v4732;
                    v4928 = v4730;
                    v4929 = v4731;
                    _pc = 4922u;
                }
            }
            if (_pc == 4747u) {
                v4748 = (245760u & v4739);
                v4749 = (0u == v4748);
                if (v4749) {
                    _pc = 4751u;
                } else {
                    v4793 = v4739;
                    v4794 = v4748;
                    v4795 = v4732;
                    v4796 = v4730;
                    v4797 = v4731;
                    _pc = 4792u;
                }
            }
            if (_pc == 4751u) {
                uint v4752 = (v4739 >> 9u);
                float v4753 = asfloat(v3133);
                bool v4754 = (v4570 < v4753);
                uint v4755 = (1u & v4752);
                bool v4756 = (1u == v4755);
                v4757 = (v4756 != true);
                bool v4758 = (v4754 ? v4757 : true);
                if (v4758) {
                    v4789 = v3138;
                    v4790 = v3133;
                    _pc = 4788u;
                } else {
                    _pc = 4759u;
                }
            }
            if (_pc == 4759u) {
                v4760 = (48u | v4616);
                uint v4761 = (v4760 >> 16u);
                uint v4762 = (v4761 | v4625);
                v4763 = min(v4762, 2097151u);
                uint v4764 = (v4763 << 3u);
                float4 v4765 = float4(asfloat(g_srv_t254.Load2(v4764)), 0.0f, 0.0f);
                float v4766 = v4765.x;
                float v4767 = v4765.y;
                uint v4768 = asuint(v4766);
                v4769 = asuint(v4767);
                v4770 = (v4768 & 2147483647u);
                bool v4771 = (v4770 == 0u);
                if (v4771) {
                    _pc = 4772u;
                } else {
                    _pc = 4776u;
                }
            }
            if (_pc == 4772u) {
                uint v4773 = (v4763 % 4095u);
                uint v4774 = (v4773 + 1u);
                uint v4775 = (v4774 << 2u);
                g_uav_u253.Store(v4775, v4763);
                _pc = 4776u;
            }
            if (_pc == 4776u) {
                uint v4777 = (v29 + v4770);
                v4778 = min(v4777, 2097151u);
                uint v4781 = (v4760 & 65535u);
                uint v4782 = (v4769 + v4781);
                float4 v4783 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4778)).Load(v4782)), 0.0f, 0.0f, 0.0f);
                float v4784 = v4783.x;
                uint v4785 = asuint(v4784);
                v4786 = (1023u & v4785);
                v4789 = v4786;
                v4790 = v4575;
                _pc = 4788u;
            }
            if (_pc == 4788u) {
                v4791 = (v4757 ? 4294967295u : 0u);
                v4793 = v3136;
                v4794 = v3160;
                v4795 = v4789;
                v4796 = v4791;
                v4797 = v4790;
                _pc = 4792u;
            }
            if (_pc == 4792u) {
                if (v4749) {
                    v4915 = v4616;
                    v4916 = v4793;
                    v4917 = v4620;
                    v4918 = v4794;
                    v4919 = v4795;
                    v4920 = v4796;
                    v4921 = v4797;
                    _pc = 4914u;
                } else {
                    _pc = 4798u;
                }
            }
            if (_pc == 4798u) {
                v4799 = (131072u & v4793);
                uint v4800 = (v4799 << 14u);
                v4801 = (v4800 | v3160);
                float v4802 = asfloat(v3136);
                bool v4803 = (v4570 < v4802);
                if (v4803) {
                    _pc = 4805u;
                } else {
                    v4909 = v4616;
                    v4910 = v3136;
                    v4911 = v4620;
                    v4912 = v4801;
                    _pc = 4908u;
                }
            }
            if (_pc == 4805u) {
                bool v4806 = (0u == v4799);
                if (v4806) {
                    _pc = 4808u;
                } else {
                    v4905 = v4616;
                    v4906 = v4620;
                    v4907 = v4801;
                    _pc = 4904u;
                }
            }
            if (_pc == 4808u) {
                if (v4652) {
                    v4896 = 4294967295u;
                    v4897 = v4620;
                    _pc = 4895u;
                } else {
                    _pc = 4809u;
                }
            }
            if (_pc == 4809u) {
                v4810 = (60u | v4616);
                v4811 = (v4075 >> 3u);
                uint v4812 = (v4810 >> 16u);
                uint v4813 = (v4812 | v4625);
                v4814 = min(v4813, 2097151u);
                uint v4815 = (v4814 << 3u);
                float4 v4816 = float4(asfloat(g_srv_t254.Load2(v4815)), 0.0f, 0.0f);
                float v4817 = v4816.x;
                float v4818 = v4816.y;
                uint v4819 = asuint(v4817);
                v4820 = asuint(v4818);
                v4821 = (v4819 & 2147483647u);
                bool v4822 = (v4821 == 0u);
                if (v4822) {
                    _pc = 4823u;
                } else {
                    _pc = 4827u;
                }
            }
            if (_pc == 4823u) {
                uint v4824 = (v4814 % 4095u);
                uint v4825 = (v4824 + 1u);
                uint v4826 = (v4825 << 2u);
                g_uav_u253.Store(v4826, v4814);
                _pc = 4827u;
            }
            if (_pc == 4827u) {
                uint v4828 = (v29 + v4821);
                v4829 = min(v4828, 2097151u);
                uint v4832 = (v4810 & 65535u);
                uint v4833 = (v4820 + v4832);
                float4 v4834 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4829)).Load(v4833)), 0.0f, 0.0f, 0.0f);
                float v4835 = v4834.x;
                uint v4836 = asuint(v4835);
                uint v4837 = (7u & v4075);
                uint64_t v4838 = uint64_t(v4811);
                uint64_t v4839 = (v4838 << 6ull);
                uint v4840 = uint(v4839);
                uint64_t v4841 = (v4839 >> 32ull);
                uint v4842 = uint(v4841);
                uint v4843 = (v4837 << 2u);
                uint v4844 = (v4843 + 52u);
                bool v4845 = (2u > v4837);
                bool v4846 = (v4621 && v4845);
                bool v4847 = (v4610 && v4846);
                uint v4848 = (v4847 ? v4844 : 52u);
                v4849 = (v4848 + v4840);
                bool v4850 = (v4849 < v4848);
                bool v4851 = (v4621 && v4850);
                bool v4852 = (v4610 && v4851);
                uint v4853 = (v4852 ? 1u : 0u);
                uint v4854 = (v4842 + v4853);
                uint64_t v4855 = uint64_t(v4836);
                uint64_t v4856 = (v4855 << 8ull);
                uint v4857 = uint(v4856);
                uint64_t v4858 = (v4856 >> 32ull);
                uint v4859 = uint(v4858);
                v4860 = (v4849 + v4857);
                bool v4861 = (v4860 < v4849);
                bool v4862 = (v4621 && v4861);
                bool v4863 = (v4610 && v4862);
                uint v4864 = (v4854 + v4859);
                uint v4865 = (v4863 ? 1u : 0u);
                uint v4866 = (v4864 + v4865);
                uint v4867 = (v4860 >> 16u);
                uint v4868 = (v4866 & 255u);
                uint v4869 = (v4868 << 16u);
                uint v4870 = (v4867 | v4869);
                v4871 = min(v4870, 2097151u);
                uint v4872 = (v4871 << 3u);
                float4 v4873 = float4(asfloat(g_srv_t254.Load2(v4872)), 0.0f, 0.0f);
                float v4874 = v4873.x;
                float v4875 = v4873.y;
                uint v4876 = asuint(v4874);
                v4877 = asuint(v4875);
                v4878 = (v4876 & 2147483647u);
                bool v4879 = (v4878 == 0u);
                if (v4879) {
                    _pc = 4880u;
                } else {
                    _pc = 4884u;
                }
            }
            if (_pc == 4880u) {
                uint v4881 = (v4871 % 4095u);
                uint v4882 = (v4881 + 1u);
                uint v4883 = (v4882 << 2u);
                g_uav_u253.Store(v4883, v4871);
                _pc = 4884u;
            }
            if (_pc == 4884u) {
                uint v4885 = (v29 + v4878);
                v4886 = min(v4885, 2097151u);
                uint v4889 = (v4860 & 65535u);
                uint v4890 = (v4877 + v4889);
                float4 v4891 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4886)).Load(v4890)), 0.0f, 0.0f, 0.0f);
                float v4892 = v4891.x;
                v4893 = asuint(v4892);
                v4896 = v4893;
                v4897 = v4849;
                _pc = 4895u;
            }
            if (_pc == 4895u) {
                uint v4898 = (v4896 << 15u);
                uint v4899 = (v4801 & 2147483648u);
                uint v4900 = (v4899 | v4795);
                v4901 = (2147450880u & v4898);
                uint v4902 = (v4900 | v4901);
                v4903 = (v4902 | 16384u);
                v4905 = v4901;
                v4906 = v4897;
                v4907 = v4903;
                _pc = 4904u;
            }
            if (_pc == 4904u) {
                v4909 = v4905;
                v4910 = v4575;
                v4911 = v4906;
                v4912 = v4907;
                _pc = 4908u;
            }
            if (_pc == 4908u) {
                v4915 = v4909;
                v4916 = v4910;
                v4917 = v4911;
                v4918 = v4912;
                v4919 = v3138;
                v4920 = 0u;
                v4921 = v3133;
                _pc = 4914u;
            }
            if (_pc == 4914u) {
                v4923 = v4915;
                v4924 = v4916;
                v4925 = v4917;
                v4926 = v4918;
                v4927 = v4919;
                v4928 = v4920;
                v4929 = v4921;
                _pc = 4922u;
            }
            if (_pc == 4922u) {
                if (v4745) {
                    v4970 = v3141;
                    v4971 = v3142;
                    v4972 = v4924;
                    v4973 = v4926;
                    v4974 = v4927;
                    v4975 = v4928;
                    v4976 = v4929;
                    _pc = 4969u;
                } else {
                    _pc = 4930u;
                }
            }
            if (_pc == 4930u) {
                float v4931 = asfloat(v3142);
                bool v4932 = (v4570 < v4931);
                if (v4932) {
                    _pc = 4934u;
                } else {
                    v4966 = v3141;
                    v4967 = v3142;
                    _pc = 4965u;
                }
            }
            if (_pc == 4934u) {
                v4935 = (48u | v4923);
                uint v4936 = (v4935 >> 16u);
                uint v4937 = (v4925 & 255u);
                uint v4938 = (v4937 << 16u);
                uint v4939 = (v4936 | v4938);
                v4940 = min(v4939, 2097151u);
                uint v4941 = (v4940 << 3u);
                float4 v4942 = float4(asfloat(g_srv_t254.Load2(v4941)), 0.0f, 0.0f);
                float v4943 = v4942.x;
                float v4944 = v4942.y;
                uint v4945 = asuint(v4943);
                v4946 = asuint(v4944);
                v4947 = (v4945 & 2147483647u);
                bool v4948 = (v4947 == 0u);
                if (v4948) {
                    _pc = 4949u;
                } else {
                    _pc = 4953u;
                }
            }
            if (_pc == 4949u) {
                uint v4950 = (v4940 % 4095u);
                uint v4951 = (v4950 + 1u);
                uint v4952 = (v4951 << 2u);
                g_uav_u253.Store(v4952, v4940);
                _pc = 4953u;
            }
            if (_pc == 4953u) {
                uint v4954 = (v29 + v4947);
                v4955 = min(v4954, 2097151u);
                uint v4958 = (v4935 & 65535u);
                uint v4959 = (v4946 + v4958);
                float4 v4960 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v4955)).Load(v4959)), 0.0f, 0.0f, 0.0f);
                float v4961 = v4960.x;
                uint v4962 = asuint(v4961);
                uint v4963 = (1023u & v4962);
                v4964 = (1u + v4963);
                v4966 = v4964;
                v4967 = v4575;
                _pc = 4965u;
            }
            if (_pc == 4965u) {
                v4970 = v4966;
                v4971 = v4967;
                v4972 = v3136;
                v4973 = v3160;
                v4974 = v3138;
                v4975 = 0u;
                v4976 = v3133;
                _pc = 4969u;
            }
            if (_pc == 4969u) {
                v4978 = v4976;
                v4979 = v4972;
                v4980 = v4974;
                v4981 = v4970;
                v4982 = v4971;
                v4983 = v4973;
                v4984 = v4975;
                v4985 = v4976;
                _pc = 4977u;
            }
            if (_pc == 4977u) {
                bool v4986 = (v4741 != true);
                float v4987 = asfloat(v3135);
                float v4988 = min(v4987, v4570);
                uint v4994 = asuint(v4988);
                v4995 = (v4986 ? v4994 : v3135);
                v4996 = (v4986 ? 0u : v4984);
                bool v4997 = (4294967295u == v4996);
                v4998 = (v4997 ? v4592 : v3144);
                v4999 = (v4997 ? v4603 : v3143);
                v5000 = (v4997 ? v4076 : v3146);
                v5001 = (v4997 ? v4075 : v3145);
                v5002 = (v4997 ? v4605 : v3140);
                v5003 = (v4997 ? v4575 : v3147);
                v5005 = v4978;
                v5006 = v4995;
                v5007 = v4979;
                v5008 = v4980;
                v5009 = v4981;
                v5010 = v4982;
                v5011 = v4983;
                v5012 = v5003;
                v5013 = v4999;
                v5014 = v4998;
                v5015 = v5002;
                v5016 = v5000;
                v5017 = v5001;
                v5018 = v4996;
                v5019 = v4985;
                _pc = 5004u;
            }
            if (_pc == 5004u) {
                v5022 = v5005;
                v5023 = v5006;
                v5024 = v5007;
                v5025 = v5008;
                v5026 = v5015;
                v5027 = v5009;
                v5028 = v5010;
                v5029 = v5013;
                v5030 = v5014;
                v5031 = v5017;
                v5032 = v5016;
                v5033 = v5012;
                v5034 = v5011;
                v5035 = v4581;
                v5036 = v5018;
                v5037 = v5019;
                _pc = 5021u;
            }
            if (_pc == 5021u) {
                uint v5038 = (14u & v4549);
                bool v5039 = (4u == v5038);
                if (v5039) {
                    _pc = 5041u;
                } else {
                    v5117 = v4545;
                    v5118 = v5035;
                    v5119 = v4008;
                    v5120 = v4009;
                    v5121 = 4294967295u;
                    v5122 = 4294967295u;
                    v5123 = 4294967295u;
                    _pc = 5116u;
                }
            }
            if (_pc == 5041u) {
                uint v5042 = (v4009 & 4u);
                uint v5043 = (v5042 | 1u);
                uint v5044 = (v4010 & 4u);
                uint v5045 = (v5044 | 2u);
                uint v5046 = (v4011 << 29u);
                uint v5047 = (v4008 << 29u);
                uint v5048 = (v5043 << 29u);
                uint v5049 = (v5048 | v4009);
                uint v5050 = (v5045 << 29u);
                v5051 = (v5050 | v4010);
                uint v5052 = (v4011 | v5046);
                uint v5053 = (v5052 | 1610612736u);
                uint v5054 = (v5047 & 2147483648u);
                uint v5055 = (v5054 | v4008);
                bool v5056 = (v5049 < v5051);
                uint v5057 = (v5056 ? v5049 : v5051);
                bool v5058 = (v5057 < v5053);
                uint v5059 = (v5058 ? v5057 : v5053);
                bool v5060 = (v5049 > v5051);
                uint v5061 = (v5060 ? v5049 : v5051);
                bool v5062 = (v5061 < v5053);
                uint v5063 = (v5062 ? v5061 : v5053);
                bool v5064 = (v5057 > v5063);
                v5065 = (v5064 ? v5057 : v5063);
                bool v5066 = (v5061 > v5053);
                v5067 = (v5066 ? v5061 : v5053);
                bool v5068 = (v5055 < v5059);
                v5069 = (v5068 ? v5055 : v5059);
                bool v5070 = (v5055 > v5059);
                v5071 = (v5070 ? v5055 : v5059);
                bool v5072 = (v4545 != v5035);
                if (v5072) {
                    _pc = 5074u;
                } else {
                    v5106 = v5069;
                    v5107 = v5051;
                    v5108 = v5067;
                    v5109 = v5065;
                    v5110 = v5071;
                    _pc = 5105u;
                }
            }
            if (_pc == 5074u) {
                bool v5075 = (v5071 < v5065);
                uint v5076 = (v5075 ? v5071 : v5065);
                bool v5077 = (v5071 > v5065);
                uint v5078 = (v5077 ? v5071 : v5065);
                bool v5079 = (v5078 < v5067);
                uint v5080 = (v5079 ? v5078 : v5067);
                bool v5081 = (v5076 > v5080);
                v5082 = (v5081 ? v5076 : v5080);
                bool v5083 = (v5076 < v5067);
                uint v5084 = (v5083 ? v5076 : v5067);
                bool v5085 = (v5078 > v5067);
                uint v5086 = (v5085 ? v5078 : v5067);
                uint v5087 = (v5069 & 536870911u);
                uint v5088 = (v5087 << 3u);
                uint v5089 = uint(int(v5088) >> int(3u));
                uint v5090 = (v5082 & 536870911u);
                uint v5091 = (v5090 << 3u);
                uint v5092 = uint(int(v5091) >> int(3u));
                uint v5093 = (v5084 & 536870911u);
                uint v5094 = (v5093 << 3u);
                uint v5095 = uint(int(v5094) >> int(3u));
                bool v5096 = (v5092 == v4545);
                bool v5097 = (v5095 == v4545);
                uint v5098 = (v5096 ? v5086 : 4294967295u);
                bool v5099 = (v5089 == v4545);
                uint v5100 = (v5097 ? v5082 : v5098);
                v5101 = (v5099 ? v5082 : 4294967295u);
                bool v5102 = (v5097 || v5099);
                v5103 = (v5102 ? v5086 : 4294967295u);
                v5104 = (v5099 ? v5084 : v5100);
                v5106 = v5104;
                v5107 = v5082;
                v5108 = 4294967295u;
                v5109 = v5101;
                v5110 = v5103;
                _pc = 5105u;
            }
            if (_pc == 5105u) {
                uint v5111 = (v5106 & 536870911u);
                uint v5112 = (v5111 << 3u);
                v5113 = uint(int(v5112) >> int(3u));
                bool v5114 = (int(4294967295u) > int(v5106));
                v5115 = (v5114 ? v5113 : v5035);
                v5117 = v5115;
                v5118 = v5113;
                v5119 = v5113;
                v5120 = v5107;
                v5121 = v5108;
                v5122 = v5109;
                v5123 = v5110;
                _pc = 5116u;
            }
            if (_pc == 5116u) {
                v5125 = v5022;
                v5126 = v4075;
                v5127 = v5023;
                v5128 = v5024;
                v5129 = v4076;
                v5130 = v5025;
                v5131 = v4537;
                v5132 = v5026;
                v5133 = v5027;
                v5134 = v5028;
                v5135 = v5029;
                v5136 = v5030;
                v5137 = v5031;
                v5138 = v5032;
                v5139 = v5033;
                v5140 = v4078;
                v5141 = v4079;
                v5142 = v4080;
                v5143 = v4081;
                v5144 = v4538;
                v5145 = v4539;
                v5146 = v4540;
                v5147 = v4541;
                v5148 = v4542;
                v5149 = v4543;
                v5150 = v4544;
                v5151 = v5117;
                v5152 = v5034;
                v5153 = v4546;
                v5154 = 3u;
                v5155 = v4547;
                v5156 = v5118;
                v5157 = v5119;
                v5158 = v5120;
                v5159 = v5121;
                v5160 = v5122;
                v5161 = v5123;
                v5162 = v5036;
                v5163 = v5037;
                _pc = 5124u;
            }
            if (_pc == 5124u) {
                bool v5164 = (3u != v5154);
                if (v5164) {
                    _pc = 5168u; break;
                } else {
                    _pc = 5165u;
                }
            }
            if (_pc == 5165u) {
                v5166 = (v3131 + 1u);
                bool v5167 = (v5166 < 4096u);
                if (v5167) {
                    v3131 = v5166;
                    v3132 = v3171;
                    v3133 = v5125;
                    v3134 = v5126;
                    v3135 = v5127;
                    v3136 = v5128;
                    v3137 = v5129;
                    v3138 = v5130;
                    v3139 = v5131;
                    v3140 = v5132;
                    v3141 = v5133;
                    v3142 = v5134;
                    v3143 = v5135;
                    v3144 = v5136;
                    v3145 = v5137;
                    v3146 = v5138;
                    v3147 = v5139;
                    v3148 = v5140;
                    v3149 = v5141;
                    v3150 = v5142;
                    v3151 = v5143;
                    v3152 = v5144;
                    v3153 = v5145;
                    v3154 = v5146;
                    v3155 = v5147;
                    v3156 = v5148;
                    v3157 = v5149;
                    v3158 = v5150;
                    v3159 = v5151;
                    v3160 = v5152;
                    v3161 = v5153;
                    v3162 = v5155;
                    v3163 = v5156;
                    v3164 = v5157;
                    v3165 = v5158;
                    v3166 = v5159;
                    v3167 = v5160;
                    v3168 = v5161;
                    v3169 = v5162;
                    v3170 = v5163;
                    _pc = 3130u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
    if (_pc == 5168u) {
        float v5169 = asfloat(v5128);
        float v5170 = asfloat(v5139);
        bool v5171 = (v5169 < v5170);
        v5172 = (v5171 ? v5152 : 0u);
        float v5173 = asfloat(v5125);
        bool v5174 = (v5173 <= v5170);
        v5175 = (v5174 ? v5130 : 31u);
        v5176 = (4u & v5137);
        bool v5177 = (0u == v5137);
        if (v5177) {
            _pc = 5179u;
        } else {
            v7105 = v5127;
            v7106 = v3171;
            v7107 = v5176;
            v7108 = v2966;
            v7109 = v5132;
            v7110 = v5133;
            v7111 = v5134;
            v7112 = v5135;
            v7113 = v5136;
            v7114 = v5137;
            v7115 = v5138;
            v7116 = v5139;
            v7117 = 0u;
            v7118 = 0u;
            v7119 = v3096;
            v7120 = v3098;
            v7121 = v5145;
            v7122 = v5146;
            v7123 = v5155;
            v7124 = v5157;
            _pc = 7104u;
        }
    }
    if (_pc == 5179u) {
        bool v5180 = (v522 <= 0.0f);
        if (v5180) {
            v5202 = 0u;
            v5203 = v5141;
            _pc = 5201u;
        } else {
            _pc = 5181u;
        }
    }
    if (_pc == 5181u) {
        float v5182 = (v3084 * v3084);
        float v5185 = (v3084 * v245);
        float v5189 = mad(v3082, v3082, v5182);
        float v5190 = mad(v3082, v233, v5185);
        float v5191 = mad(v3086, v3086, v5189);
        v5192 = asuint(v5191);
        float v5193 = mad(v3086, v253, v5190);
        float v5194 = (asfloat(0x80000000u) - v5191);
        float v5195 = mad(v522, v522, v5194);
        float v5196 = mad(v5193, v5193, v5195);
        float v5197 = sqrt(v5196);
        float v5198 = (v5197 - v5193);
        v5199 = asuint(v5198);
        v5202 = v5199;
        v5203 = v5192;
        _pc = 5201u;
    }
    if (_pc == 5201u) {
        float v5204 = asfloat(v2966);
        v5205 = asfloat(v5202);
        float v5206 = (v5204 - v5205);
        v5207 = asuint(v5206);
        bool v5208 = (0.0f < v5206);
        if (v5208) {
            _pc = 5210u;
        } else {
            v7105 = v5127;
            v7106 = v3171;
            v7107 = v5176;
            v7108 = v2966;
            v7109 = v5132;
            v7110 = v5133;
            v7111 = v5134;
            v7112 = v5135;
            v7113 = v5136;
            v7114 = v5137;
            v7115 = v5138;
            v7116 = v5139;
            v7117 = v5202;
            v7118 = 0u;
            v7119 = v3096;
            v7120 = v3098;
            v7121 = v5145;
            v7122 = v5146;
            v7123 = v5155;
            v7124 = v5157;
            _pc = 7104u;
        }
    }
    if (_pc == 5210u) {
        v5223 = mad(v5205, v233, v3082);
        v5224 = asuint(v5223);
        v5225 = mad(v5205, v245, v3084);
        v5226 = asuint(v5225);
        v5227 = mad(v5205, v253, v3086);
        v5228 = asuint(v5227);
        bool v5241 = (v5240 == 0u);
        if (v5241) {
            _pc = 5242u;
        } else {
            _pc = 5246u;
        }
    }
    if (_pc == 5242u) {
        uint v5243 = (v5233 % 4095u);
        uint v5244 = (v5243 + 1u);
        uint v5245 = (v5244 << 2u);
        g_uav_u253.Store(v5245, v5233);
        _pc = 5246u;
    }
    if (_pc == 5246u) {
        float4 v5253 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5248)).Load(v5252)), 0.0f, 0.0f, 0.0f);
        float v5254 = v5253.x;
        v5255 = asuint(v5254);
        lds[v3129] = 4294967295u;
        v5257 = 0u;
        v5258 = 0u;
        v5259 = v3127;
        v5260 = 0u;
        v5261 = v5127;
        v5262 = v5128;
        v5263 = v5207;
        v5264 = 0u;
        v5265 = 0u;
        v5266 = v5224;
        v5267 = v5132;
        v5268 = v5133;
        v5269 = v5134;
        v5270 = v5135;
        v5271 = v5136;
        v5272 = 0u;
        v5273 = 0u;
        v5274 = v5226;
        v5275 = v5203;
        v5276 = 0u;
        v5277 = v3096;
        v5278 = v3098;
        v5279 = v5228;
        v5280 = v238;
        v5281 = v249;
        v5282 = v254;
        v5283 = v5255;
        v5284 = v5219;
        v5285 = 0u;
        v5286 = v5255;
        v5287 = v5155;
        v5288 = v5157;
        v5289 = 4294967295u;
        v5290 = 4294967295u;
        v5291 = 4294967295u;
        _pc = 5256u;
    }
    if (_pc == 5256u) {
        while (true) {
            v5292 = (v5258 + 1u);
            bool v5293 = (int(1u) > int(v5286));
            if (v5293) {
                _pc = 5295u;
            } else {
                v5539 = v5259;
                v5540 = v5283;
                v5541 = 3u;
                v5542 = v5285;
                v5543 = v5286;
                v5544 = v5287;
                _pc = 5538u;
            }
            if (_pc == 5295u) {
                uint v5296 = (2044u & v5259);
                uint v5297 = (v5259 >> 7u);
                v5298 = (v5297 & 4095u);
                uint v5299 = (v5296 >> 2u);
                uint v5300 = v5299;
                InterlockedExchange(lds[v5300], 4294967295u, v5301);
                bool v5302 = (int(0u) < int(v5301));
                uint v5303 = (v5259 >> 20u);
                uint v5304 = (v5302 ? v5303 : v5296);
                uint v5305 = (4294967168u + v5259);
                uint v5306 = (v5302 ? v5305 : v5259);
                uint v5307 = uint(int(v5301) >> int(2u));
                uint v5308 = (v5307 & 1u);
                uint v5309 = (v5308 << 31u);
                uint v5310 = uint(int(v5309) >> int(31u));
                v5311 = (v5302 ? v5310 : v5287);
                bool v5312 = (v5298 == v5304);
                uint v5313 = (v5306 & 524287u);
                uint v5314 = (v5302 ? v5313 : v5296);
                uint v5315 = (v5311 ^ 4294967295u);
                uint v5316 = (v5311 & v5301);
                uint v5317 = (v5315 & v5283);
                uint v5318 = (v5316 | v5317);
                v5319 = (v5302 ? v5318 : v5283);
                bool v5320 = (v5302 && v5312);
                uint v5321 = (v5320 ? v5314 : v5306);
                v5322 = (v5302 ? v5321 : v5259);
                uint v5323 = (v5320 ? 4u : 3u);
                v5324 = (v5302 ? v5323 : v5296);
                if (v5302) {
                    v5539 = v5322;
                    v5540 = v5319;
                    v5541 = v5324;
                    v5542 = v5285;
                    v5543 = v5301;
                    v5544 = v5311;
                    _pc = 5538u;
                } else {
                    _pc = 5325u;
                }
            }
            if (_pc == 5325u) {
                bool v5326 = (0u != v5298);
                if (v5326) {
                    _pc = 5328u;
                } else {
                    v5539 = v5322;
                    v5540 = v5319;
                    v5541 = 0u;
                    v5542 = v5285;
                    v5543 = v5301;
                    v5544 = v5311;
                    _pc = 5538u;
                }
            }
            if (_pc == 5328u) {
                uint v5329 = (2044u & v5322);
                uint64_t v5330 = uint64_t(v5284);
                uint64_t v5331 = (v5330 << 8ull);
                v5332 = uint(v5331);
                uint64_t v5333 = (v5331 >> 32ull);
                v5334 = uint(v5333);
                v5335 = (262144u | v5329);
                bool v5336 = (0u == v5285);
                if (v5336) {
                    _pc = 5338u;
                } else {
                    v5397 = v5285;
                    v5398 = v5311;
                    _pc = 5396u;
                }
            }
            if (_pc == 5338u) {
                v5339 = (52u | v5332);
                v5340 = (56u | v5332);
                uint v5341 = (v5339 >> 16u);
                uint v5342 = (v5334 & 255u);
                v5343 = (v5342 << 16u);
                uint v5344 = (v5341 | v5343);
                v5345 = min(v5344, 2097151u);
                uint v5346 = (v5345 << 3u);
                float4 v5347 = float4(asfloat(g_srv_t254.Load2(v5346)), 0.0f, 0.0f);
                float v5348 = v5347.x;
                float v5349 = v5347.y;
                uint v5350 = asuint(v5348);
                v5351 = asuint(v5349);
                v5352 = (v5350 & 2147483647u);
                bool v5353 = (v5352 == 0u);
                if (v5353) {
                    _pc = 5354u;
                } else {
                    _pc = 5358u;
                }
            }
            if (_pc == 5354u) {
                uint v5355 = (v5345 % 4095u);
                uint v5356 = (v5355 + 1u);
                uint v5357 = (v5356 << 2u);
                g_uav_u253.Store(v5357, v5345);
                _pc = 5358u;
            }
            if (_pc == 5358u) {
                uint v5359 = (v29 + v5352);
                v5360 = min(v5359, 2097151u);
                uint v5363 = (v5339 & 65535u);
                uint v5364 = (v5351 + v5363);
                float4 v5365 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5360)).Load(v5364)), 0.0f, 0.0f, 0.0f);
                float v5366 = v5365.x;
                v5367 = asuint(v5366);
                uint v5368 = (v5340 >> 16u);
                uint v5369 = (v5368 | v5343);
                v5370 = min(v5369, 2097151u);
                uint v5371 = (v5370 << 3u);
                float4 v5372 = float4(asfloat(g_srv_t254.Load2(v5371)), 0.0f, 0.0f);
                float v5373 = v5372.x;
                float v5374 = v5372.y;
                uint v5375 = asuint(v5373);
                v5376 = asuint(v5374);
                v5377 = (v5375 & 2147483647u);
                bool v5378 = (v5377 == 0u);
                if (v5378) {
                    _pc = 5379u;
                } else {
                    _pc = 5383u;
                }
            }
            if (_pc == 5379u) {
                uint v5380 = (v5370 % 4095u);
                uint v5381 = (v5380 + 1u);
                uint v5382 = (v5381 << 2u);
                g_uav_u253.Store(v5382, v5370);
                _pc = 5383u;
            }
            if (_pc == 5383u) {
                uint v5384 = (v29 + v5377);
                v5385 = min(v5384, 2097151u);
                uint v5388 = (v5340 & 65535u);
                uint v5389 = (v5376 + v5388);
                float4 v5390 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5385)).Load(v5389)), 0.0f, 0.0f, 0.0f);
                float v5391 = v5390.x;
                uint v5392 = asuint(v5391);
                uint v5393 = (v5367 >> 6u);
                uint v5394 = (v5392 >> 2u);
                v5395 = (v5393 - v5394);
                v5397 = v5395;
                v5398 = v5340;
                _pc = 5396u;
            }
            if (_pc == 5396u) {
                uint v5399 = (v5319 >> 3u);
                uint v5400 = (v5399 - v5397);
                uint v5401 = (v5400 << 2u);
                v5402 = (v5401 + v5332);
                bool v5403 = (v5402 < v5401);
                uint v5404 = (v5403 ? 1u : 0u);
                uint v5405 = (v5334 + v5404);
                uint v5406 = (v5402 >> 16u);
                uint v5407 = (v5405 & 255u);
                uint v5408 = (v5407 << 16u);
                uint v5409 = (v5406 | v5408);
                v5410 = min(v5409, 2097151u);
                uint v5411 = (v5410 << 3u);
                float4 v5412 = float4(asfloat(g_srv_t254.Load2(v5411)), 0.0f, 0.0f);
                float v5413 = v5412.x;
                float v5414 = v5412.y;
                uint v5415 = asuint(v5413);
                v5416 = asuint(v5414);
                v5417 = (v5415 & 2147483647u);
                bool v5418 = (v5417 == 0u);
                if (v5418) {
                    _pc = 5419u;
                } else {
                    _pc = 5423u;
                }
            }
            if (_pc == 5419u) {
                uint v5420 = (v5410 % 4095u);
                uint v5421 = (v5420 + 1u);
                uint v5422 = (v5421 << 2u);
                g_uav_u253.Store(v5422, v5410);
                _pc = 5423u;
            }
            if (_pc == 5423u) {
                uint v5424 = (v29 + v5417);
                v5425 = min(v5424, 2097151u);
                uint v5428 = (v5402 & 65535u);
                uint v5429 = (v5416 + v5428);
                float4 v5430 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5425)).Load(v5429)), 0.0f, 0.0f, 0.0f);
                float v5431 = v5430.x;
                v5432 = asuint(v5431);
                bool v5433 = (int(1u) > int(v5432));
                if (v5433) {
                    _pc = 5435u;
                } else {
                    v5539 = v5335;
                    v5540 = v5319;
                    v5541 = 3u;
                    v5542 = v5397;
                    v5543 = v5432;
                    v5544 = v5398;
                    _pc = 5538u;
                }
            }
            if (_pc == 5435u) {
                bool v5436 = (int(0u) < int(v5265));
                if (v5436) {
                    _pc = 5438u;
                } else {
                    v5534 = 0u;
                    v5535 = v5397;
                    v5536 = v5432;
                    _pc = 5533u;
                }
            }
            if (_pc == 5438u) {
                bool v5452 = (v5451 == 0u);
                if (v5452) {
                    _pc = 5453u;
                } else {
                    _pc = 5457u;
                }
            }
            if (_pc == 5453u) {
                uint v5454 = (v5444 % 4095u);
                uint v5455 = (v5454 + 1u);
                uint v5456 = (v5455 << 2u);
                g_uav_u253.Store(v5456, v5444);
                _pc = 5457u;
            }
            if (_pc == 5457u) {
                float4 v5464 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5459)).Load(v5463)), 0.0f, 0.0f, 0.0f);
                float v5465 = v5464.x;
                v5466 = asuint(v5465);
                bool v5477 = (v5476 == 0u);
                if (v5477) {
                    _pc = 5478u;
                } else {
                    _pc = 5482u;
                }
            }
            if (_pc == 5478u) {
                uint v5479 = (v5469 % 4095u);
                uint v5480 = (v5479 + 1u);
                uint v5481 = (v5480 << 2u);
                g_uav_u253.Store(v5481, v5469);
                _pc = 5482u;
            }
            if (_pc == 5482u) {
                float4 v5489 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5484)).Load(v5488)), 0.0f, 0.0f, 0.0f);
                float v5490 = v5489.x;
                v5491 = asuint(v5490);
                uint v5492 = (v5265 >> 3u);
                uint64_t v5493 = uint64_t(v5492);
                uint64_t v5494 = (v5493 << 6ull);
                uint v5495 = uint(v5494);
                uint64_t v5496 = (v5494 >> 32ull);
                uint v5497 = uint(v5496);
                v5498 = (v5441 + v5495);
                bool v5499 = (v5498 < v5441);
                uint v5500 = (v5222 + v5497);
                uint v5501 = (v5499 ? 1u : 0u);
                uint v5502 = (v5500 + v5501);
                uint v5503 = (v5498 >> 16u);
                uint v5504 = (v5502 & 255u);
                uint v5505 = (v5504 << 16u);
                uint v5506 = (v5503 | v5505);
                v5507 = min(v5506, 2097151u);
                uint v5508 = (v5507 << 3u);
                float4 v5509 = float4(asfloat(g_srv_t254.Load2(v5508)), 0.0f, 0.0f);
                float v5510 = v5509.x;
                float v5511 = v5509.y;
                uint v5512 = asuint(v5510);
                v5513 = asuint(v5511);
                v5514 = (v5512 & 2147483647u);
                bool v5515 = (v5514 == 0u);
                if (v5515) {
                    _pc = 5516u;
                } else {
                    _pc = 5520u;
                }
            }
            if (_pc == 5516u) {
                uint v5517 = (v5507 % 4095u);
                uint v5518 = (v5517 + 1u);
                uint v5519 = (v5518 << 2u);
                g_uav_u253.Store(v5519, v5507);
                _pc = 5520u;
            }
            if (_pc == 5520u) {
                uint v5521 = (v29 + v5514);
                v5522 = min(v5521, 2097151u);
                uint v5525 = (v5498 & 65535u);
                uint v5526 = (v5513 + v5525);
                float4 v5527 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5522)).Load(v5526)), 0.0f, 0.0f, 0.0f);
                float v5528 = v5527.x;
                v5529 = asuint(v5528);
                uint v5530 = (v5466 >> 6u);
                uint v5531 = (v5491 >> 2u);
                v5532 = (v5530 - v5531);
                v5534 = 4u;
                v5535 = v5532;
                v5536 = v5529;
                _pc = 5533u;
            }
            if (_pc == 5533u) {
                v5539 = v5335;
                v5540 = v5265;
                v5541 = v5534;
                v5542 = v5535;
                v5543 = v5536;
                v5544 = v5398;
                _pc = 5538u;
            }
            if (_pc == 5538u) {
                bool v5545 = (v520 > v5292);
                uint v5546 = (v5545 ? v5541 : 0u);
                bool v5547 = (4u == v5546);
                v5548 = (v5547 ? 3u : v5546);
                v5549 = (v5547 ? v5219 : v5284);
                v5550 = (v5547 ? v238 : v5280);
                v5551 = (v5547 ? v249 : v5281);
                v5552 = (v5547 ? v254 : v5282);
                v5553 = (v5547 ? v5224 : v5266);
                v5554 = (v5547 ? v5226 : v5274);
                v5555 = (v5547 ? v5228 : v5279);
                v5556 = (v5547 ? 0u : v5265);
                bool v5557 = (3u == v5548);
                if (v5557) {
                    _pc = 5559u;
                } else {
                    v7064 = v5539;
                    v7065 = v5260;
                    v7066 = v5261;
                    v7067 = v5262;
                    v7068 = v5263;
                    v7069 = v5264;
                    v7070 = v5556;
                    v7071 = v5553;
                    v7072 = v5267;
                    v7073 = v5268;
                    v7074 = v5269;
                    v7075 = v5270;
                    v7076 = v5271;
                    v7077 = v5272;
                    v7078 = v5273;
                    v7079 = v5554;
                    v7080 = v5275;
                    v7081 = v5276;
                    v7082 = v5277;
                    v7083 = v5278;
                    v7084 = v5555;
                    v7085 = v5550;
                    v7086 = v5551;
                    v7087 = v5552;
                    v7088 = v5540;
                    v7089 = v5549;
                    v7090 = v5548;
                    v7091 = v5542;
                    v7092 = v5543;
                    v7093 = v5544;
                    v7094 = v5288;
                    v7095 = v5289;
                    v7096 = v5290;
                    v7097 = v5291;
                    _pc = 7063u;
                }
            }
            if (_pc == 5559u) {
                v5560 = asfloat(v5550);
                v5561 = (1.0f / v5560);
                uint v5562 = reversebits(1u);
                v5563 = uint64_t(v5549);
                uint64_t v5564 = (v5563 << 5ull);
                uint v5565 = uint(v5564);
                uint64_t v5566 = (v5564 >> 32ull);
                uint v5567 = uint(v5566);
                v5568 = asfloat(v5551);
                v5569 = (1.0f / v5568);
                v5570 = (6u & v5543);
                v5571 = asfloat(v5552);
                v5572 = (1.0f / v5571);
                v5573 = (v5565 + v5543);
                bool v5574 = (v5573 < v5565);
                uint v5575 = (v5574 ? 1u : 0u);
                uint v5576 = (v5567 + v5575);
                v5577 = asfloat(v5263);
                v5578 = asfloat(v5553);
                v5579 = asfloat(v5554);
                v5580 = asfloat(v5555);
                uint v5581 = (v5562 & 255u);
                uint64_t v5582 = uint64_t(v5581);
                uint64_t v5583 = (v5582 << 32ull);
                uint64_t v5584 = (v5583 << 8ull);
                uint64_t v5585 = uint64_t(v5573);
                uint64_t v5586 = uint64_t(v5576);
                uint64_t v5587 = (v5586 << 32ull);
                uint64_t v5588 = (v5585 | v5587);
                uint64_t v5589 = (v5588 >> 3ull);
                uint64_t v5590 = (v5589 << 6ull);
                uint64_t v5591 = (v5584 + v5590);
                v5592 = uint(v5591);
                uint64_t v5593 = (v5591 >> 32ull);
                v5594 = uint(v5593);
                uint v5595 = (v5592 >> 16u);
                uint v5596 = (v5594 & 255u);
                uint v5597 = (v5596 << 16u);
                uint v5598 = (v5595 | v5597);
                v5599 = min(v5598, 2097151u);
                uint v5600 = (v5599 << 3u);
                float4 v5601 = float4(asfloat(g_srv_t254.Load2(v5600)), 0.0f, 0.0f);
                float v5602 = v5601.x;
                float v5603 = v5601.y;
                uint v5604 = asuint(v5602);
                v5605 = asuint(v5603);
                v5606 = (v5604 & 2147483647u);
                bool v5607 = (v5606 == 0u);
                if (v5607) {
                    _pc = 5608u;
                } else {
                    _pc = 5612u;
                }
            }
            if (_pc == 5608u) {
                uint v5609 = (v5599 % 4095u);
                uint v5610 = (v5609 + 1u);
                uint v5611 = (v5610 << 2u);
                g_uav_u253.Store(v5611, v5599);
                _pc = 5612u;
            }
            if (_pc == 5612u) {
                v5613 = (v5606 != 0u);
                uint v5614 = (v29 + v5606);
                v5615 = min(v5614, 2097151u);
                uint v5618 = (v5592 & 65535u);
                v5619 = (v5605 + v5618);
                v5620 = (v5573 & 7u);
                uint v5621 = (v5573 & 6u);
                bool v5622 = (v5621 == 4u);
                v5623 = (v5620 < 4u);
                if (v5622) {
                    _pc = 5785u;
                } else {
                    _pc = 5624u;
                }
            }
            if (_pc == 5624u) {
                if (v5623) {
                    _pc = 5625u;
                } else {
                    v6127 = 2139095040u;
                    v6128 = 1065353216u;
                    v6129 = 0u;
                    v6130 = 0u;
                    _pc = 6126u;
                }
            }
            if (_pc == 5785u) {
                float4 v5786 = asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load4(v5619));
                float v5787 = v5786.x;
                v5788 = asuint(v5787);
                float v5789 = v5786.y;
                v5790 = asuint(v5789);
                float v5791 = v5786.z;
                v5792 = asuint(v5791);
                float v5793 = v5786.w;
                v5794 = asuint(v5793);
                bool v5795 = (v5620 == 5u);
                if (v5795) {
                    _pc = 5863u;
                } else {
                    _pc = 5796u;
                }
            }
            if (_pc == 5625u) {
                uint v5626 = (v5619 + 60u);
                float4 v5627 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load(v5626)), 0.0f, 0.0f, 0.0f);
                float v5628 = v5627.x;
                uint v5629 = asuint(v5628);
                uint v5630 = (v5620 << 3u);
                uint v5631 = (v5629 >> v5630);
                uint v5632 = (v5631 & 3u);
                uint v5633 = (v5631 >> 2u);
                uint v5634 = (v5633 & 3u);
                uint v5635 = (3u - v5632);
                uint v5636 = (v5635 - v5634);
                uint v5637 = (v5636 & 3u);
                bool v5638 = (v5620 == 0u);
                bool v5639 = (v5620 == 1u);
                bool v5640 = (v5620 == 2u);
                uint v5641 = (v5640 ? 1074u : 66u);
                uint v5642 = (v5639 ? 561u : v5641);
                uint v5643 = (v5638 ? 528u : v5642);
                uint v5644 = (v5637 << 2u);
                uint v5645 = (v5643 >> v5644);
                uint v5646 = (v5645 & 15u);
                uint v5647 = (v5646 * 12u);
                uint v5648 = (v5619 + v5647);
                float4 v5649 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load3(v5648)), 0.0f);
                float v5650 = v5649.x;
                float v5651 = v5649.y;
                float v5652 = v5649.z;
                float v5653 = (v5650 - v5578);
                float v5654 = (v5651 - v5579);
                float v5655 = (v5652 - v5580);
                uint v5656 = (v5632 << 2u);
                uint v5657 = (v5643 >> v5656);
                uint v5658 = (v5657 & 15u);
                uint v5659 = (v5658 * 12u);
                uint v5660 = (v5619 + v5659);
                float4 v5661 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load3(v5660)), 0.0f);
                float v5662 = v5661.x;
                float v5663 = v5661.y;
                float v5664 = v5661.z;
                float v5665 = (v5662 - v5578);
                float v5666 = (v5663 - v5579);
                float v5667 = (v5664 - v5580);
                uint v5668 = (v5634 << 2u);
                uint v5669 = (v5643 >> v5668);
                uint v5670 = (v5669 & 15u);
                uint v5671 = (v5670 * 12u);
                uint v5672 = (v5619 + v5671);
                float4 v5673 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load3(v5672)), 0.0f);
                float v5674 = v5673.x;
                float v5675 = v5673.y;
                float v5676 = v5673.z;
                float v5677 = (v5674 - v5578);
                float v5678 = (v5675 - v5579);
                float v5679 = (v5676 - v5580);
                float v5680 = abs(v5560);
                float v5681 = abs(v5568);
                float v5682 = abs(v5571);
                bool v5683 = (v5680 >= v5681);
                bool v5684 = (v5680 >= v5682);
                bool v5685 = (v5681 >= v5682);
                bool v5686 = (v5683 && v5684);
                bool v5687 = (v5683 != true);
                bool v5688 = (v5687 && v5685);
                float v5689 = (v5688 ? v5568 : v5571);
                float v5690 = (v5686 ? v5560 : v5689);
                bool v5691 = (v5690 < 0.0f);
                float v5692 = (v5688 ? v5571 : v5560);
                float v5693 = (v5686 ? v5568 : v5692);
                float v5694 = (v5688 ? v5560 : v5568);
                float v5695 = (v5686 ? v5571 : v5694);
                float v5696 = (v5691 ? v5695 : v5693);
                float v5697 = (v5691 ? v5693 : v5695);
                float v5698 = (v5688 ? v5569 : v5572);
                float v5699 = (v5686 ? v5561 : v5698);
                float v5700 = (v5696 * v5699);
                float v5701 = (v5697 * v5699);
                float v5702 = (v5688 ? v5655 : v5653);
                float v5703 = (v5686 ? v5654 : v5702);
                float v5704 = (v5688 ? v5653 : v5654);
                float v5705 = (v5686 ? v5655 : v5704);
                float v5706 = (v5691 ? v5705 : v5703);
                float v5707 = (v5691 ? v5703 : v5705);
                float v5708 = (v5688 ? v5654 : v5655);
                float v5709 = (v5686 ? v5653 : v5708);
                float v5710 = (v5700 * v5709);
                float v5711 = (v5706 - v5710);
                float v5712 = (v5701 * v5709);
                float v5713 = (v5707 - v5712);
                float v5714 = (v5699 * v5709);
                float v5715 = (v5688 ? v5667 : v5665);
                float v5716 = (v5686 ? v5666 : v5715);
                float v5717 = (v5688 ? v5665 : v5666);
                float v5718 = (v5686 ? v5667 : v5717);
                float v5719 = (v5691 ? v5718 : v5716);
                float v5720 = (v5691 ? v5716 : v5718);
                float v5721 = (v5688 ? v5666 : v5667);
                float v5722 = (v5686 ? v5665 : v5721);
                float v5723 = (v5700 * v5722);
                float v5724 = (v5719 - v5723);
                float v5725 = (v5701 * v5722);
                float v5726 = (v5720 - v5725);
                float v5727 = (v5699 * v5722);
                float v5728 = (v5688 ? v5679 : v5677);
                float v5729 = (v5686 ? v5678 : v5728);
                float v5730 = (v5688 ? v5677 : v5678);
                float v5731 = (v5686 ? v5679 : v5730);
                float v5732 = (v5691 ? v5731 : v5729);
                float v5733 = (v5691 ? v5729 : v5731);
                float v5734 = (v5688 ? v5678 : v5679);
                float v5735 = (v5686 ? v5677 : v5734);
                float v5736 = (v5700 * v5735);
                float v5737 = (v5732 - v5736);
                float v5738 = (v5701 * v5735);
                float v5739 = (v5733 - v5738);
                float v5740 = (v5699 * v5735);
                float v5741 = (v5737 * v5726);
                float v5742 = (v5739 * v5724);
                float v5743 = (v5741 - v5742);
                float v5744 = (v5711 * v5739);
                float v5745 = (v5713 * v5737);
                float v5746 = (v5744 - v5745);
                float v5747 = (v5724 * v5713);
                float v5748 = (v5726 * v5711);
                float v5749 = (v5747 - v5748);
                bool v5750 = (v5743 < 0.0f);
                bool v5751 = (v5746 < 0.0f);
                bool v5752 = (v5749 < 0.0f);
                bool v5753 = (v5750 || v5751);
                bool v5754 = (v5753 || v5752);
                bool v5755 = (v5743 > 0.0f);
                bool v5756 = (v5746 > 0.0f);
                bool v5757 = (v5749 > 0.0f);
                bool v5758 = (v5755 || v5756);
                bool v5759 = (v5758 || v5757);
                bool v5760 = (v5754 && v5759);
                bool v5761 = (v5760 != true);
                float v5762 = (v5746 + v5749);
                float v5763 = (v5743 + v5762);
                float v5764 = (v5743 * v5714);
                float v5765 = (v5746 * v5727);
                float v5766 = (v5764 + v5765);
                float v5767 = (v5749 * v5740);
                float v5768 = (v5766 + v5767);
                bool v5769 = (v5763 > 0.0f);
                bool v5770 = (v5768 >= 0.0f);
                bool v5771 = (v5769 && v5770);
                bool v5772 = (v5763 < 0.0f);
                bool v5773 = (v5768 <= 0.0f);
                bool v5774 = (v5772 && v5773);
                bool v5775 = (v5771 || v5774);
                bool v5776 = (v5761 && v5775);
                float v5777 = (v5776 ? v5768 : asfloat(0x7f800000u));
                v5778 = asuint(v5777);
                float v5779 = (v5776 ? v5763 : 1.0f);
                v5780 = asuint(v5779);
                float v5781 = (v5776 ? v5746 : 0.0f);
                v5782 = asuint(v5781);
                float v5783 = (v5776 ? v5749 : 0.0f);
                v5784 = asuint(v5783);
                v6127 = v5778;
                v6128 = v5780;
                v6129 = v5782;
                v6130 = v5784;
                _pc = 6126u;
            }
            if (_pc == 5796u) {
                uint v5797 = (v5619 + 16u);
                float4 v5798 = asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load4(v5797));
                float v5799 = v5798.x;
                uint v5800 = asuint(v5799);
                float v5801 = v5798.y;
                uint v5802 = asuint(v5801);
                float v5803 = v5798.z;
                uint v5804 = asuint(v5803);
                float v5805 = v5798.w;
                uint v5806 = asuint(v5805);
                uint v5807 = (v5619 + 32u);
                float4 v5808 = asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load4(v5807));
                float v5809 = v5808.x;
                uint v5810 = asuint(v5809);
                float v5811 = v5808.y;
                uint v5812 = asuint(v5811);
                float v5813 = v5808.z;
                uint v5814 = asuint(v5813);
                float v5815 = v5808.w;
                uint v5816 = asuint(v5815);
                uint v5817 = (v5619 + 48u);
                float4 v5818 = asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load4(v5817));
                float v5819 = v5818.x;
                uint v5820 = asuint(v5819);
                float v5821 = v5818.y;
                uint v5822 = asuint(v5821);
                float v5823 = v5818.z;
                uint v5824 = asuint(v5823);
                float v5825 = v5818.w;
                uint v5826 = asuint(v5825);
                v5827 = f16tof32(v5800);
                uint v5828 = (v5800 >> 16u);
                v5829 = f16tof32(v5828);
                v5830 = f16tof32(v5802);
                uint v5831 = (v5802 >> 16u);
                v5832 = f16tof32(v5831);
                v5833 = f16tof32(v5804);
                uint v5834 = (v5804 >> 16u);
                v5835 = f16tof32(v5834);
                v5836 = f16tof32(v5806);
                uint v5837 = (v5806 >> 16u);
                v5838 = f16tof32(v5837);
                v5839 = f16tof32(v5810);
                uint v5840 = (v5810 >> 16u);
                v5841 = f16tof32(v5840);
                v5842 = f16tof32(v5812);
                uint v5843 = (v5812 >> 16u);
                v5844 = f16tof32(v5843);
                v5845 = f16tof32(v5814);
                uint v5846 = (v5814 >> 16u);
                v5847 = f16tof32(v5846);
                v5848 = f16tof32(v5816);
                uint v5849 = (v5816 >> 16u);
                v5850 = f16tof32(v5849);
                v5851 = f16tof32(v5820);
                uint v5852 = (v5820 >> 16u);
                v5853 = f16tof32(v5852);
                v5854 = f16tof32(v5822);
                uint v5855 = (v5822 >> 16u);
                v5856 = f16tof32(v5855);
                v5857 = f16tof32(v5824);
                uint v5858 = (v5824 >> 16u);
                v5859 = f16tof32(v5858);
                v5860 = f16tof32(v5826);
                uint v5861 = (v5826 >> 16u);
                v5862 = f16tof32(v5861);
                v5929 = v5613;
                v5930 = v5827;
                v5931 = v5829;
                v5932 = v5830;
                v5933 = v5832;
                v5934 = v5833;
                v5935 = v5835;
                v5936 = v5836;
                v5937 = v5838;
                v5938 = v5839;
                v5939 = v5841;
                v5940 = v5842;
                v5941 = v5844;
                v5942 = v5845;
                v5943 = v5847;
                v5944 = v5848;
                v5945 = v5850;
                v5946 = v5851;
                v5947 = v5853;
                v5948 = v5854;
                v5949 = v5856;
                v5950 = v5857;
                v5951 = v5859;
                v5952 = v5860;
                v5953 = v5862;
                _pc = 5928u;
            }
            if (_pc == 5863u) {
                uint v5864 = (v5619 + 16u);
                float4 v5865 = asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load4(v5864));
                v5866 = v5865.x;
                v5867 = v5865.y;
                v5868 = v5865.z;
                v5869 = v5865.w;
                uint v5870 = (v5619 + 32u);
                float4 v5871 = asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load4(v5870));
                v5872 = v5871.x;
                v5873 = v5871.y;
                v5874 = v5871.z;
                v5875 = v5871.w;
                uint v5876 = (v5619 + 48u);
                float4 v5877 = asfloat(heap_rwbab(NonUniformResourceIndex(v5615)).Load4(v5876));
                v5878 = v5877.x;
                v5879 = v5877.y;
                v5880 = v5877.z;
                v5881 = v5877.w;
                v5882 = (v5592 + 64u);
                bool v5883 = (v5882 < v5592);
                uint v5884 = (v5883 ? 1u : 0u);
                uint v5885 = (v5594 + v5884);
                uint v5886 = (v5882 >> 16u);
                uint v5887 = (v5885 & 255u);
                uint v5888 = (v5887 << 16u);
                uint v5889 = (v5886 | v5888);
                v5890 = min(v5889, 2097151u);
                uint v5891 = (v5890 << 3u);
                float4 v5892 = float4(asfloat(g_srv_t254.Load2(v5891)), 0.0f, 0.0f);
                float v5893 = v5892.x;
                float v5894 = v5892.y;
                uint v5895 = asuint(v5893);
                v5896 = asuint(v5894);
                v5897 = (v5895 & 2147483647u);
                bool v5898 = (v5897 == 0u);
                if (v5898) {
                    _pc = 5899u;
                } else {
                    _pc = 5903u;
                }
            }
            if (_pc == 5899u) {
                uint v5900 = (v5890 % 4095u);
                uint v5901 = (v5900 + 1u);
                uint v5902 = (v5901 << 2u);
                g_uav_u253.Store(v5902, v5890);
                _pc = 5903u;
            }
            if (_pc == 5903u) {
                v5904 = (v5897 != 0u);
                uint v5905 = (v29 + v5897);
                v5906 = min(v5905, 2097151u);
                uint v5909 = (v5882 & 65535u);
                uint v5910 = (v5896 + v5909);
                float4 v5911 = asfloat(heap_rwbab(NonUniformResourceIndex(v5906)).Load4(v5910));
                v5912 = v5911.x;
                v5913 = v5911.y;
                v5914 = v5911.z;
                v5915 = v5911.w;
                uint v5916 = (v5910 + 16u);
                float4 v5917 = asfloat(heap_rwbab(NonUniformResourceIndex(v5906)).Load4(v5916));
                v5918 = v5917.x;
                v5919 = v5917.y;
                v5920 = v5917.z;
                v5921 = v5917.w;
                uint v5922 = (v5910 + 32u);
                float4 v5923 = asfloat(heap_rwbab(NonUniformResourceIndex(v5906)).Load4(v5922));
                v5924 = v5923.x;
                v5925 = v5923.y;
                v5926 = v5923.z;
                v5927 = v5923.w;
                v5929 = v5904;
                v5930 = v5866;
                v5931 = v5867;
                v5932 = v5868;
                v5933 = v5869;
                v5934 = v5872;
                v5935 = v5873;
                v5936 = v5874;
                v5937 = v5875;
                v5938 = v5878;
                v5939 = v5879;
                v5940 = v5880;
                v5941 = v5881;
                v5942 = v5912;
                v5943 = v5913;
                v5944 = v5914;
                v5945 = v5915;
                v5946 = v5918;
                v5947 = v5919;
                v5948 = v5920;
                v5949 = v5921;
                v5950 = v5924;
                v5951 = v5925;
                v5952 = v5926;
                v5953 = v5927;
                _pc = 5928u;
            }
            if (_pc == 5928u) {
                bool v5954 = (v5613 && v5929);
                float v5955 = max(v5561, asfloat(0xff7fffffu));
                float v5956 = min(v5955, asfloat(0x7f7fffffu));
                float v5957 = max(v5569, asfloat(0xff7fffffu));
                float v5958 = min(v5957, asfloat(0x7f7fffffu));
                float v5959 = max(v5572, asfloat(0xff7fffffu));
                float v5960 = min(v5959, asfloat(0x7f7fffffu));
                float v5961 = (v5930 - v5578);
                float v5962 = (v5961 * v5956);
                float v5963 = (v5933 - v5578);
                float v5964 = (v5963 * v5956);
                float v5965 = min(v5962, v5964);
                float v5966 = max(v5962, v5964);
                float v5967 = (v5931 - v5579);
                float v5968 = (v5967 * v5958);
                float v5969 = (v5934 - v5579);
                float v5970 = (v5969 * v5958);
                float v5971 = min(v5968, v5970);
                float v5972 = max(v5968, v5970);
                float v5973 = (v5932 - v5580);
                float v5974 = (v5973 * v5960);
                float v5975 = (v5935 - v5580);
                float v5976 = (v5975 * v5960);
                float v5977 = min(v5974, v5976);
                float v5978 = max(v5974, v5976);
                float v5979 = max(v5965, v5971);
                float v5980 = max(v5979, v5977);
                float v5981 = min(v5966, v5972);
                float v5982 = min(v5981, v5978);
                float v5983 = max(v5980, 0.0f);
                bool v5984 = (v5982 >= v5983);
                bool v5985 = (v5980 < v5577);
                uint v5986 = asuint(v5930);
                uint v5987 = (v5986 & 2147483647u);
                bool v5988 = (v5987 > 2139095040u);
                bool v5989 = (v5988 != true);
                bool v5990 = (v5984 && v5985);
                bool v5991 = (v5990 && v5989);
                bool v5992 = (v5788 != 4294967295u);
                bool v5993 = (v5991 && v5992);
                bool v5994 = (v5993 && v5613);
                uint v5995 = (v5994 ? v5788 : 4294967295u);
                float v5996 = (v5994 ? v5980 : asfloat(0x7f800000u));
                float v5997 = (v5936 - v5578);
                float v5998 = (v5997 * v5956);
                float v5999 = (v5939 - v5578);
                float v6000 = (v5999 * v5956);
                float v6001 = min(v5998, v6000);
                float v6002 = max(v5998, v6000);
                float v6003 = (v5937 - v5579);
                float v6004 = (v6003 * v5958);
                float v6005 = (v5940 - v5579);
                float v6006 = (v6005 * v5958);
                float v6007 = min(v6004, v6006);
                float v6008 = max(v6004, v6006);
                float v6009 = (v5938 - v5580);
                float v6010 = (v6009 * v5960);
                float v6011 = (v5941 - v5580);
                float v6012 = (v6011 * v5960);
                float v6013 = min(v6010, v6012);
                float v6014 = max(v6010, v6012);
                float v6015 = max(v6001, v6007);
                float v6016 = max(v6015, v6013);
                float v6017 = min(v6002, v6008);
                float v6018 = min(v6017, v6014);
                float v6019 = max(v6016, 0.0f);
                bool v6020 = (v6018 >= v6019);
                bool v6021 = (v6016 < v5577);
                uint v6022 = asuint(v5936);
                uint v6023 = (v6022 & 2147483647u);
                bool v6024 = (v6023 > 2139095040u);
                bool v6025 = (v6024 != true);
                bool v6026 = (v6020 && v6021);
                bool v6027 = (v6026 && v6025);
                bool v6028 = (v5790 != 4294967295u);
                bool v6029 = (v6027 && v6028);
                bool v6030 = (v6029 && v5613);
                uint v6031 = (v6030 ? v5790 : 4294967295u);
                float v6032 = (v6030 ? v6016 : asfloat(0x7f800000u));
                float v6033 = (v5942 - v5578);
                float v6034 = (v6033 * v5956);
                float v6035 = (v5945 - v5578);
                float v6036 = (v6035 * v5956);
                float v6037 = min(v6034, v6036);
                float v6038 = max(v6034, v6036);
                float v6039 = (v5943 - v5579);
                float v6040 = (v6039 * v5958);
                float v6041 = (v5946 - v5579);
                float v6042 = (v6041 * v5958);
                float v6043 = min(v6040, v6042);
                float v6044 = max(v6040, v6042);
                float v6045 = (v5944 - v5580);
                float v6046 = (v6045 * v5960);
                float v6047 = (v5947 - v5580);
                float v6048 = (v6047 * v5960);
                float v6049 = min(v6046, v6048);
                float v6050 = max(v6046, v6048);
                float v6051 = max(v6037, v6043);
                float v6052 = max(v6051, v6049);
                float v6053 = min(v6038, v6044);
                float v6054 = min(v6053, v6050);
                float v6055 = max(v6052, 0.0f);
                bool v6056 = (v6054 >= v6055);
                bool v6057 = (v6052 < v5577);
                uint v6058 = asuint(v5942);
                uint v6059 = (v6058 & 2147483647u);
                bool v6060 = (v6059 > 2139095040u);
                bool v6061 = (v6060 != true);
                bool v6062 = (v6056 && v6057);
                bool v6063 = (v6062 && v6061);
                bool v6064 = (v5792 != 4294967295u);
                bool v6065 = (v6063 && v6064);
                bool v6066 = (v6065 && v5954);
                uint v6067 = (v6066 ? v5792 : 4294967295u);
                float v6068 = (v6066 ? v6052 : asfloat(0x7f800000u));
                float v6069 = (v5948 - v5578);
                float v6070 = (v6069 * v5956);
                float v6071 = (v5951 - v5578);
                float v6072 = (v6071 * v5956);
                float v6073 = min(v6070, v6072);
                float v6074 = max(v6070, v6072);
                float v6075 = (v5949 - v5579);
                float v6076 = (v6075 * v5958);
                float v6077 = (v5952 - v5579);
                float v6078 = (v6077 * v5958);
                float v6079 = min(v6076, v6078);
                float v6080 = max(v6076, v6078);
                float v6081 = (v5950 - v5580);
                float v6082 = (v6081 * v5960);
                float v6083 = (v5953 - v5580);
                float v6084 = (v6083 * v5960);
                float v6085 = min(v6082, v6084);
                float v6086 = max(v6082, v6084);
                float v6087 = max(v6073, v6079);
                float v6088 = max(v6087, v6085);
                float v6089 = min(v6074, v6080);
                float v6090 = min(v6089, v6086);
                float v6091 = max(v6088, 0.0f);
                bool v6092 = (v6090 >= v6091);
                bool v6093 = (v6088 < v5577);
                uint v6094 = asuint(v5948);
                uint v6095 = (v6094 & 2147483647u);
                bool v6096 = (v6095 > 2139095040u);
                bool v6097 = (v6096 != true);
                bool v6098 = (v6092 && v6093);
                bool v6099 = (v6098 && v6097);
                bool v6100 = (v5794 != 4294967295u);
                bool v6101 = (v6099 && v6100);
                bool v6102 = (v6101 && v5954);
                uint v6103 = (v6102 ? v5794 : 4294967295u);
                float v6104 = (v6102 ? v6088 : asfloat(0x7f800000u));
                bool v6105 = (v6032 < v5996);
                float v6106 = (v6105 ? v6032 : v5996);
                float v6107 = (v6105 ? v5996 : v6032);
                uint v6108 = (v6105 ? v6031 : v5995);
                uint v6109 = (v6105 ? v5995 : v6031);
                bool v6110 = (v6104 < v6068);
                float v6111 = (v6110 ? v6104 : v6068);
                float v6112 = (v6110 ? v6068 : v6104);
                uint v6113 = (v6110 ? v6103 : v6067);
                uint v6114 = (v6110 ? v6067 : v6103);
                bool v6115 = (v6111 < v6106);
                float v6116 = (v6115 ? v6106 : v6111);
                v6117 = (v6115 ? v6113 : v6108);
                uint v6118 = (v6115 ? v6108 : v6113);
                bool v6119 = (v6112 < v6107);
                float v6120 = (v6119 ? v6112 : v6107);
                uint v6121 = (v6119 ? v6114 : v6109);
                v6122 = (v6119 ? v6109 : v6114);
                bool v6123 = (v6116 < v6120);
                v6124 = (v6123 ? v6118 : v6121);
                v6125 = (v6123 ? v6121 : v6118);
                v6127 = v6117;
                v6128 = v6124;
                v6129 = v6125;
                v6130 = v6122;
                _pc = 6126u;
            }
            if (_pc == 6126u) {
                v6131 = (7u & v5543);
                bool v6132 = (4u != v5570);
                if (v6132) {
                    _pc = 6134u;
                } else {
                    v6194 = v5264;
                    v6195 = v5556;
                    v6196 = v5553;
                    v6197 = v5554;
                    v6198 = v5275;
                    v6199 = v5276;
                    v6200 = v5277;
                    v6201 = v5278;
                    v6202 = v5555;
                    v6203 = v5550;
                    v6204 = v5551;
                    v6205 = v5552;
                    _pc = 6193u;
                }
            }
            if (_pc == 6134u) {
                uint v6135 = (v5543 >> 3u);
                uint64_t v6136 = (v5563 << 8ull);
                uint v6137 = uint(v6136);
                uint64_t v6138 = (v6136 >> 32ull);
                uint v6139 = uint(v6138);
                uint64_t v6140 = uint64_t(v6135);
                uint64_t v6141 = (v6140 << 6ull);
                uint v6142 = uint(v6141);
                uint64_t v6143 = (v6141 >> 32ull);
                uint v6144 = uint(v6143);
                uint v6145 = (v6137 + v6142);
                bool v6146 = (v6145 < v6137);
                uint v6147 = (v6139 + v6144);
                uint v6148 = (v6146 ? 1u : 0u);
                uint v6149 = (v6147 + v6148);
                v6150 = (6u == v6131);
                v6151 = (48u | v6145);
                v6152 = (v6150 ? v238 : v5550);
                v6153 = (v6150 ? v249 : v5551);
                uint v6154 = (v6151 >> 16u);
                uint v6155 = (v6149 & 255u);
                uint v6156 = (v6155 << 16u);
                uint v6157 = (v6154 | v6156);
                v6158 = min(v6157, 2097151u);
                uint v6159 = (v6158 << 3u);
                float4 v6160 = float4(asfloat(g_srv_t254.Load2(v6159)), 0.0f, 0.0f);
                float v6161 = v6160.x;
                float v6162 = v6160.y;
                uint v6163 = asuint(v6161);
                v6164 = asuint(v6162);
                v6165 = (v6163 & 2147483647u);
                bool v6166 = (v6165 == 0u);
                if (v6166) {
                    _pc = 6167u;
                } else {
                    _pc = 6171u;
                }
            }
            if (_pc == 6167u) {
                uint v6168 = (v6158 % 4095u);
                uint v6169 = (v6168 + 1u);
                uint v6170 = (v6169 << 2u);
                g_uav_u253.Store(v6170, v6158);
                _pc = 6171u;
            }
            if (_pc == 6171u) {
                uint v6172 = (v29 + v6165);
                v6173 = min(v6172, 2097151u);
                uint v6176 = (v6151 & 65535u);
                uint v6177 = (v6164 + v6176);
                float4 v6178 = asfloat(heap_rwbab(NonUniformResourceIndex(v6173)).Load4(v6177));
                float v6179 = v6178.x;
                v6180 = asuint(v6179);
                float v6181 = v6178.y;
                v6182 = asuint(v6181);
                float v6183 = v6178.z;
                v6184 = asuint(v6183);
                float v6185 = v6178.w;
                v6186 = asuint(v6185);
                v6187 = (v6150 ? v254 : v5552);
                v6188 = (v6150 ? v5224 : v5553);
                v6189 = (v6150 ? v5226 : v5554);
                v6190 = (v6150 ? v5228 : v5555);
                v6191 = (v6150 ? v5543 : v5556);
                v6192 = (v6150 ? v5264 : v5543);
                v6194 = v6192;
                v6195 = v6191;
                v6196 = v6188;
                v6197 = v6189;
                v6198 = v6180;
                v6199 = v6182;
                v6200 = v6184;
                v6201 = v6186;
                v6202 = v6190;
                v6203 = v6152;
                v6204 = v6153;
                v6205 = v6187;
                _pc = 6193u;
            }
            if (_pc == 6193u) {
                bool v6206 = (v5291 < v5290);
                v6207 = (v6206 ? v5291 : v5290);
                bool v6208 = (v6207 < v5289);
                v6209 = (v6208 ? v6207 : v5289);
                bool v6210 = (4294967295u != v6209);
                if (v6210) {
                    _pc = 6212u;
                } else {
                    v6248 = v5539;
                    _pc = 6247u;
                }
            }
            if (_pc == 6212u) {
                bool v6213 = (v5291 > v5290);
                v6214 = (v6213 ? v5291 : v5290);
                bool v6215 = (v6214 < v5289);
                uint v6216 = (v6215 ? v6214 : v5289);
                bool v6217 = (v6207 > v6216);
                v6218 = (v6217 ? v6207 : v6216);
                bool v6219 = (4294967295u != v6218);
                if (v6219) {
                    _pc = 6221u;
                } else {
                    v6241 = v5539;
                    _pc = 6240u;
                }
            }
            if (_pc == 6221u) {
                bool v6222 = (v6214 > v5289);
                uint v6223 = (v6222 ? v6214 : v5289);
                bool v6224 = (4294967295u != v6223);
                uint v6225 = (128u + v5539);
                v6226 = (v6224 ? v6225 : v5539);
                uint v6227 = (v6223 & 536870911u);
                v6228 = (v6224 ? v6227 : v6223);
                uint v6229 = (2044u & v6226);
                v6230 = (v6224 ? v6229 : v5290);
                if (v6224) {
                    _pc = 6231u;
                } else {
                    _pc = 6234u;
                }
            }
            if (_pc == 6231u) {
                uint v6232 = (v6230 >> 2u);
                uint v6233 = v6232;
                lds[v6233] = v6228;
                _pc = 6234u;
            }
            if (_pc == 6234u) {
                v6235 = (128u + v6226);
                uint v6236 = (v6218 & 536870911u);
                uint v6237 = (2044u & v6235);
                uint v6238 = (v6237 >> 2u);
                uint v6239 = v6238;
                lds[v6239] = v6236;
                v6241 = v6235;
                _pc = 6240u;
            }
            if (_pc == 6240u) {
                v6242 = (128u + v6241);
                uint v6243 = (v6209 & 536870911u);
                uint v6244 = (2044u & v6242);
                uint v6245 = (v6244 >> 2u);
                uint v6246 = v6245;
                lds[v6246] = v6243;
                v6248 = v6242;
                _pc = 6247u;
            }
            if (_pc == 6247u) {
                bool v6249 = (6u == v5570);
                if (v6249) {
                    _pc = 6251u;
                } else {
                    v6656 = v6248;
                    v6657 = v5260;
                    v6658 = v6196;
                    v6659 = v6197;
                    v6660 = v6202;
                    v6661 = v6203;
                    v6662 = v6204;
                    v6663 = v6205;
                    v6664 = v5540;
                    v6665 = v5549;
                    v6666 = v5542;
                    v6667 = v5543;
                    v6668 = v6131;
                    _pc = 6655u;
                }
            }
            if (_pc == 6251u) {
                uint v6252 = (3657433088u & v6198);
                v6253 = (7u != v6131);
                v6254 = (0u != v6252);
                bool v6255 = (v6254 != true);
                bool v6256 = (v6253 ? v6255 : true);
                if (v6256) {
                    v6642 = v6248;
                    v6643 = v5260;
                    v6644 = v6196;
                    v6645 = v6197;
                    v6646 = v6202;
                    v6647 = v6203;
                    v6648 = v6204;
                    v6649 = v6205;
                    v6650 = v5540;
                    v6651 = v5549;
                    v6652 = 8u;
                    v6653 = v5542;
                    v6654 = 4294967295u;
                    _pc = 6641u;
                } else {
                    _pc = 6257u;
                }
            }
            if (_pc == 6257u) {
                uint v6258 = (v5543 >> 3u);
                uint64_t v6259 = uint64_t(v6258);
                uint64_t v6260 = (v6259 << 6ull);
                uint v6261 = uint(v6260);
                uint64_t v6262 = (v6260 >> 32ull);
                uint v6263 = uint(v6262);
                v6264 = (v6261 + v5211);
                bool v6265 = (v6264 < v6261);
                v6266 = (1073741823u & v6200);
                bool v6267 = (v6254 && v6265);
                bool v6268 = (v6253 && v6267);
                uint v6269 = (v5222 + v6263);
                uint v6270 = (v6268 ? 1u : 0u);
                v6271 = (v6269 + v6270);
                uint v6272 = (v6248 << 13u);
                v6273 = (1073741823u != v6266);
                uint v6274 = (v6272 & 4293918720u);
                v6275 = (v6274 | v6248);
                v6276 = (v6264 + 64u);
                bool v6277 = (v6276 < v6264);
                uint v6278 = (v6277 ? 1u : 0u);
                uint v6279 = (v6271 + v6278);
                uint v6280 = (v6276 >> 16u);
                uint v6281 = (v6279 & 255u);
                uint v6282 = (v6281 << 16u);
                uint v6283 = (v6280 | v6282);
                v6284 = min(v6283, 2097151u);
                uint v6285 = (v6284 << 3u);
                float4 v6286 = float4(asfloat(g_srv_t254.Load2(v6285)), 0.0f, 0.0f);
                float v6287 = v6286.x;
                float v6288 = v6286.y;
                uint v6289 = asuint(v6287);
                v6290 = asuint(v6288);
                v6291 = (v6289 & 2147483647u);
                bool v6292 = (v6291 == 0u);
                if (v6292) {
                    _pc = 6293u;
                } else {
                    _pc = 6297u;
                }
            }
            if (_pc == 6293u) {
                uint v6294 = (v6284 % 4095u);
                uint v6295 = (v6294 + 1u);
                uint v6296 = (v6295 << 2u);
                g_uav_u253.Store(v6296, v6284);
                _pc = 6297u;
            }
            if (_pc == 6297u) {
                uint v6298 = (v29 + v6291);
                v6299 = min(v6298, 2097151u);
                uint v6302 = (v6276 & 65535u);
                uint v6303 = (v6290 + v6302);
                float4 v6304 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6299)).Load3(v6303)), 0.0f);
                v6305 = v6304.x;
                v6306 = v6304.y;
                v6307 = v6304.z;
                bool v6308 = (v6254 && v6273);
                bool v6309 = (v6253 && v6308);
                v6310 = (v6309 ? v6266 : 4294967295u);
                bool v6311 = (int(4294967295u) < int(v6200));
                if (v6311) {
                    _pc = 6313u;
                } else {
                    v6597 = v6196;
                    v6598 = v6197;
                    v6599 = v6202;
                    v6600 = v6203;
                    v6601 = v6204;
                    v6602 = v6205;
                    _pc = 6596u;
                }
            }
            if (_pc == 6313u) {
                v6314 = (v6264 + 76u);
                bool v6315 = (v6314 < v6264);
                uint v6316 = (v6315 ? 1u : 0u);
                uint v6317 = (v6271 + v6316);
                uint v6318 = (v6314 >> 16u);
                uint v6319 = (v6317 & 255u);
                uint v6320 = (v6319 << 16u);
                uint v6321 = (v6318 | v6320);
                v6322 = min(v6321, 2097151u);
                uint v6323 = (v6322 << 3u);
                float4 v6324 = float4(asfloat(g_srv_t254.Load2(v6323)), 0.0f, 0.0f);
                float v6325 = v6324.x;
                float v6326 = v6324.y;
                uint v6327 = asuint(v6325);
                v6328 = asuint(v6326);
                v6329 = (v6327 & 2147483647u);
                bool v6330 = (v6329 == 0u);
                if (v6330) {
                    _pc = 6331u;
                } else {
                    _pc = 6335u;
                }
            }
            if (_pc == 6331u) {
                uint v6332 = (v6322 % 4095u);
                uint v6333 = (v6332 + 1u);
                uint v6334 = (v6333 << 2u);
                g_uav_u253.Store(v6334, v6322);
                _pc = 6335u;
            }
            if (_pc == 6335u) {
                uint v6336 = (v29 + v6329);
                v6337 = min(v6336, 2097151u);
                uint v6340 = (v6314 & 65535u);
                uint v6341 = (v6328 + v6340);
                float4 v6342 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6337)).Load(v6341)), 0.0f, 0.0f, 0.0f);
                v6343 = v6342.x;
                v6344 = (v6264 + 80u);
                bool v6345 = (v6344 < v6264);
                uint v6346 = (v6345 ? 1u : 0u);
                uint v6347 = (v6271 + v6346);
                uint v6348 = (v6344 >> 16u);
                uint v6349 = (v6347 & 255u);
                uint v6350 = (v6349 << 16u);
                uint v6351 = (v6348 | v6350);
                v6352 = min(v6351, 2097151u);
                uint v6353 = (v6352 << 3u);
                float4 v6354 = float4(asfloat(g_srv_t254.Load2(v6353)), 0.0f, 0.0f);
                float v6355 = v6354.x;
                float v6356 = v6354.y;
                uint v6357 = asuint(v6355);
                v6358 = asuint(v6356);
                v6359 = (v6357 & 2147483647u);
                bool v6360 = (v6359 == 0u);
                if (v6360) {
                    _pc = 6361u;
                } else {
                    _pc = 6365u;
                }
            }
            if (_pc == 6361u) {
                uint v6362 = (v6352 % 4095u);
                uint v6363 = (v6362 + 1u);
                uint v6364 = (v6363 << 2u);
                g_uav_u253.Store(v6364, v6352);
                _pc = 6365u;
            }
            if (_pc == 6365u) {
                uint v6366 = (v29 + v6359);
                v6367 = min(v6366, 2097151u);
                uint v6370 = (v6344 & 65535u);
                uint v6371 = (v6358 + v6370);
                float4 v6372 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6367)).Load(v6371)), 0.0f, 0.0f, 0.0f);
                v6373 = v6372.x;
                v6374 = (v6264 + 84u);
                bool v6375 = (v6374 < v6264);
                uint v6376 = (v6375 ? 1u : 0u);
                uint v6377 = (v6271 + v6376);
                uint v6378 = (v6374 >> 16u);
                uint v6379 = (v6377 & 255u);
                uint v6380 = (v6379 << 16u);
                uint v6381 = (v6378 | v6380);
                v6382 = min(v6381, 2097151u);
                uint v6383 = (v6382 << 3u);
                float4 v6384 = float4(asfloat(g_srv_t254.Load2(v6383)), 0.0f, 0.0f);
                float v6385 = v6384.x;
                float v6386 = v6384.y;
                uint v6387 = asuint(v6385);
                v6388 = asuint(v6386);
                v6389 = (v6387 & 2147483647u);
                bool v6390 = (v6389 == 0u);
                if (v6390) {
                    _pc = 6391u;
                } else {
                    _pc = 6395u;
                }
            }
            if (_pc == 6391u) {
                uint v6392 = (v6382 % 4095u);
                uint v6393 = (v6392 + 1u);
                uint v6394 = (v6393 << 2u);
                g_uav_u253.Store(v6394, v6382);
                _pc = 6395u;
            }
            if (_pc == 6395u) {
                uint v6396 = (v29 + v6389);
                v6397 = min(v6396, 2097151u);
                uint v6400 = (v6374 & 65535u);
                uint v6401 = (v6388 + v6400);
                float4 v6402 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6397)).Load(v6401)), 0.0f, 0.0f, 0.0f);
                v6403 = v6402.x;
                v6404 = (v6264 + 88u);
                bool v6405 = (v6404 < v6264);
                uint v6406 = (v6405 ? 1u : 0u);
                uint v6407 = (v6271 + v6406);
                uint v6408 = (v6404 >> 16u);
                uint v6409 = (v6407 & 255u);
                uint v6410 = (v6409 << 16u);
                uint v6411 = (v6408 | v6410);
                v6412 = min(v6411, 2097151u);
                uint v6413 = (v6412 << 3u);
                float4 v6414 = float4(asfloat(g_srv_t254.Load2(v6413)), 0.0f, 0.0f);
                float v6415 = v6414.x;
                float v6416 = v6414.y;
                uint v6417 = asuint(v6415);
                v6418 = asuint(v6416);
                v6419 = (v6417 & 2147483647u);
                bool v6420 = (v6419 == 0u);
                if (v6420) {
                    _pc = 6421u;
                } else {
                    _pc = 6425u;
                }
            }
            if (_pc == 6421u) {
                uint v6422 = (v6412 % 4095u);
                uint v6423 = (v6422 + 1u);
                uint v6424 = (v6423 << 2u);
                g_uav_u253.Store(v6424, v6412);
                _pc = 6425u;
            }
            if (_pc == 6425u) {
                uint v6426 = (v29 + v6419);
                v6427 = min(v6426, 2097151u);
                uint v6430 = (v6404 & 65535u);
                uint v6431 = (v6418 + v6430);
                float4 v6432 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6427)).Load(v6431)), 0.0f, 0.0f, 0.0f);
                v6433 = v6432.x;
                v6434 = (v6264 + 92u);
                bool v6435 = (v6434 < v6264);
                uint v6436 = (v6435 ? 1u : 0u);
                uint v6437 = (v6271 + v6436);
                uint v6438 = (v6434 >> 16u);
                uint v6439 = (v6437 & 255u);
                uint v6440 = (v6439 << 16u);
                uint v6441 = (v6438 | v6440);
                v6442 = min(v6441, 2097151u);
                uint v6443 = (v6442 << 3u);
                float4 v6444 = float4(asfloat(g_srv_t254.Load2(v6443)), 0.0f, 0.0f);
                float v6445 = v6444.x;
                float v6446 = v6444.y;
                uint v6447 = asuint(v6445);
                v6448 = asuint(v6446);
                v6449 = (v6447 & 2147483647u);
                bool v6450 = (v6449 == 0u);
                if (v6450) {
                    _pc = 6451u;
                } else {
                    _pc = 6455u;
                }
            }
            if (_pc == 6451u) {
                uint v6452 = (v6442 % 4095u);
                uint v6453 = (v6452 + 1u);
                uint v6454 = (v6453 << 2u);
                g_uav_u253.Store(v6454, v6442);
                _pc = 6455u;
            }
            if (_pc == 6455u) {
                uint v6456 = (v29 + v6449);
                v6457 = min(v6456, 2097151u);
                uint v6460 = (v6434 & 65535u);
                uint v6461 = (v6448 + v6460);
                float4 v6462 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6457)).Load2(v6461)), 0.0f, 0.0f);
                v6463 = v6462.x;
                v6464 = v6462.y;
                v6465 = (v6264 + 100u);
                bool v6466 = (v6465 < v6264);
                uint v6467 = (v6466 ? 1u : 0u);
                uint v6468 = (v6271 + v6467);
                uint v6469 = (v6465 >> 16u);
                uint v6470 = (v6468 & 255u);
                uint v6471 = (v6470 << 16u);
                uint v6472 = (v6469 | v6471);
                v6473 = min(v6472, 2097151u);
                uint v6474 = (v6473 << 3u);
                float4 v6475 = float4(asfloat(g_srv_t254.Load2(v6474)), 0.0f, 0.0f);
                float v6476 = v6475.x;
                float v6477 = v6475.y;
                uint v6478 = asuint(v6476);
                v6479 = asuint(v6477);
                v6480 = (v6478 & 2147483647u);
                bool v6481 = (v6480 == 0u);
                if (v6481) {
                    _pc = 6482u;
                } else {
                    _pc = 6486u;
                }
            }
            if (_pc == 6482u) {
                uint v6483 = (v6473 % 4095u);
                uint v6484 = (v6483 + 1u);
                uint v6485 = (v6484 << 2u);
                g_uav_u253.Store(v6485, v6473);
                _pc = 6486u;
            }
            if (_pc == 6486u) {
                uint v6487 = (v29 + v6480);
                v6488 = min(v6487, 2097151u);
                uint v6491 = (v6465 & 65535u);
                uint v6492 = (v6479 + v6491);
                float4 v6493 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6488)).Load(v6492)), 0.0f, 0.0f, 0.0f);
                v6494 = v6493.x;
                v6495 = (v6264 + 104u);
                bool v6496 = (v6495 < v6264);
                uint v6497 = (v6496 ? 1u : 0u);
                uint v6498 = (v6271 + v6497);
                uint v6499 = (v6495 >> 16u);
                uint v6500 = (v6498 & 255u);
                uint v6501 = (v6500 << 16u);
                uint v6502 = (v6499 | v6501);
                v6503 = min(v6502, 2097151u);
                uint v6504 = (v6503 << 3u);
                float4 v6505 = float4(asfloat(g_srv_t254.Load2(v6504)), 0.0f, 0.0f);
                float v6506 = v6505.x;
                float v6507 = v6505.y;
                uint v6508 = asuint(v6506);
                v6509 = asuint(v6507);
                v6510 = (v6508 & 2147483647u);
                bool v6511 = (v6510 == 0u);
                if (v6511) {
                    _pc = 6512u;
                } else {
                    _pc = 6516u;
                }
            }
            if (_pc == 6512u) {
                uint v6513 = (v6503 % 4095u);
                uint v6514 = (v6513 + 1u);
                uint v6515 = (v6514 << 2u);
                g_uav_u253.Store(v6515, v6503);
                _pc = 6516u;
            }
            if (_pc == 6516u) {
                uint v6517 = (v29 + v6510);
                v6518 = min(v6517, 2097151u);
                uint v6521 = (v6495 & 65535u);
                uint v6522 = (v6509 + v6521);
                float4 v6523 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6518)).Load(v6522)), 0.0f, 0.0f, 0.0f);
                v6524 = v6523.x;
                v6525 = (v6264 + 108u);
                bool v6526 = (v6525 < v6264);
                uint v6527 = (v6526 ? 1u : 0u);
                uint v6528 = (v6271 + v6527);
                uint v6529 = (v6525 >> 16u);
                uint v6530 = (v6528 & 255u);
                uint v6531 = (v6530 << 16u);
                uint v6532 = (v6529 | v6531);
                v6533 = min(v6532, 2097151u);
                uint v6534 = (v6533 << 3u);
                float4 v6535 = float4(asfloat(g_srv_t254.Load2(v6534)), 0.0f, 0.0f);
                float v6536 = v6535.x;
                float v6537 = v6535.y;
                uint v6538 = asuint(v6536);
                v6539 = asuint(v6537);
                v6540 = (v6538 & 2147483647u);
                bool v6541 = (v6540 == 0u);
                if (v6541) {
                    _pc = 6542u;
                } else {
                    _pc = 6546u;
                }
            }
            if (_pc == 6542u) {
                uint v6543 = (v6533 % 4095u);
                uint v6544 = (v6543 + 1u);
                uint v6545 = (v6544 << 2u);
                g_uav_u253.Store(v6545, v6533);
                _pc = 6546u;
            }
            if (_pc == 6546u) {
                uint v6547 = (v29 + v6540);
                v6548 = min(v6547, 2097151u);
                uint v6551 = (v6525 & 65535u);
                uint v6552 = (v6539 + v6551);
                float4 v6553 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6548)).Load(v6552)), 0.0f, 0.0f, 0.0f);
                float v6554 = v6553.x;
                float v6555 = (v6343 * v5223);
                float v6560 = (v6343 * v233);
                float v6564 = (v6433 * v5223);
                float v6568 = (v6433 * v233);
                float v6571 = (v6494 * v5223);
                float v6575 = (v6494 * v233);
                float v6578 = mad(v6373, v5225, v6555);
                float v6579 = mad(v6463, v5225, v6564);
                float v6580 = mad(v6373, v245, v6560);
                float v6581 = mad(v6463, v245, v6568);
                float v6582 = mad(v6524, v5225, v6571);
                float v6583 = mad(v6524, v245, v6575);
                float v6584 = mad(v6403, v5227, v6578);
                v6585 = asuint(v6584);
                float v6586 = mad(v6464, v5227, v6579);
                v6587 = asuint(v6586);
                float v6588 = mad(v6403, v253, v6580);
                v6589 = asuint(v6588);
                float v6590 = mad(v6554, v5227, v6582);
                v6591 = asuint(v6590);
                float v6592 = mad(v6464, v253, v6581);
                v6593 = asuint(v6592);
                float v6594 = mad(v6554, v253, v6583);
                v6595 = asuint(v6594);
                v6597 = v6585;
                v6598 = v6587;
                v6599 = v6591;
                v6600 = v6589;
                v6601 = v6593;
                v6602 = v6595;
                _pc = 6596u;
            }
            if (_pc == 6596u) {
                float v6603 = asfloat(v6597);
                float v6604 = (v6603 + v6305);
                v6605 = asuint(v6604);
                uint v6606 = (v6199 >> 24u);
                float v6607 = asfloat(v6598);
                float v6608 = (v6607 + v6306);
                v6609 = asuint(v6608);
                float v6610 = asfloat(v6599);
                float v6611 = (v6610 + v6307);
                v6612 = asuint(v6611);
                uint v6613 = (2u & v6606);
                uint v6614 = (4294967293u & v5260);
                uint v6615 = (v6613 | v6614);
                uint v6616 = (v6606 ^ 1u);
                uint v6617 = (v6616 & 3u);
                uint v6618 = (v6617 << 30u);
                uint v6619 = uint(int(v6618) >> int(30u));
                uint v6620 = (1u & v6619);
                uint v6621 = (v6619 << 8u);
                uint v6622 = uint(int(v6621) >> int(8u));
                uint v6623 = (v6620 << 8u);
                uint v6624 = uint(int(v6623) >> int(8u));
                uint v6625 = (v6622 * v6624);
                uint v6626 = (12u & v6606);
                uint v6627 = (v6625 << 8u);
                uint v6628 = uint(int(v6627) >> int(8u));
                uint v6629 = (v6628 & 3u);
                uint v6630 = (v6629 | v6626);
                uint v6631 = (v6630 << 2u);
                uint v6632 = (60u & v6631);
                uint v6633 = (4294967235u & v6615);
                uint v6634 = (v6632 | v6633);
                uint v6635 = (v6199 << 7u);
                uint v6636 = (2147483520u & v6635);
                uint v6637 = (4294967168u & v6636);
                uint v6638 = (127u & v6634);
                v6639 = (v6637 | v6638);
                v6642 = v6275;
                v6643 = v6639;
                v6644 = v6605;
                v6645 = v6609;
                v6646 = v6612;
                v6647 = v6600;
                v6648 = v6601;
                v6649 = v6602;
                v6650 = v6310;
                v6651 = v6201;
                v6652 = v6131;
                v6653 = 0u;
                v6654 = v6310;
                _pc = 6641u;
            }
            if (_pc == 6641u) {
                v6656 = v6642;
                v6657 = v6643;
                v6658 = v6644;
                v6659 = v6645;
                v6660 = v6646;
                v6661 = v6647;
                v6662 = v6648;
                v6663 = v6649;
                v6664 = v6650;
                v6665 = v6651;
                v6666 = v6653;
                v6667 = v6654;
                v6668 = v6652;
                _pc = 6655u;
            }
            if (_pc == 6655u) {
                bool v6669 = (4u > v6668);
                if (v6669) {
                    _pc = 6671u;
                } else {
                    v6965 = v5261;
                    v6966 = v5262;
                    v6967 = v5263;
                    v6968 = v5267;
                    v6969 = v5268;
                    v6970 = v5269;
                    v6971 = v5270;
                    v6972 = v5271;
                    v6973 = v5272;
                    v6974 = v5273;
                    v6975 = v6667;
                    _pc = 6964u;
                }
            }
            if (_pc == 6671u) {
                bool v6672 = (0u == v6668);
                float v6673 = asfloat(v6128);
                v6674 = (1.0f / v6673);
                uint v6675 = (v6198 >> 7u);
                uint v6676 = uint(int(v6657) >> int(2u));
                uint v6677 = (v6676 & 3u);
                uint v6678 = (v6677 << 30u);
                uint v6679 = uint(int(v6678) >> int(30u));
                uint v6680 = (v6672 ? 1u : 0u);
                uint v6681 = uint(int(v6128) >> int(16u));
                uint v6682 = (v6681 << 8u);
                uint v6683 = uint(int(v6682) >> int(8u));
                uint v6684 = (v6679 << 8u);
                uint v6685 = uint(int(v6684) >> int(8u));
                uint v6686 = (v6683 * v6685);
                uint v6687 = (v6680 & v6675);
                float v6688 = asfloat(v6127);
                v6689 = (v6674 * v6688);
                v6694 = asuint(v6689);
                bool v6695 = (int(0u) > int(v6686));
                bool v6696 = (0u != v6687);
                bool v6697 = (0.0f > v6689);
                uint v6698 = (v6696 ? 1u : 4294967295u);
                bool v6699 = (v6689 >= v5577);
                v6700 = (v6698 | v6667);
                bool v6701 = (v6697 || v6699);
                bool v6702 = (v6695 || v6701);
                if (v6702) {
                    v6965 = v5261;
                    v6966 = v5262;
                    v6967 = v5263;
                    v6968 = v5267;
                    v6969 = v5268;
                    v6970 = v5269;
                    v6971 = v5270;
                    v6972 = v5271;
                    v6973 = v5272;
                    v6974 = v5273;
                    v6975 = v6700;
                    _pc = 6964u;
                } else {
                    _pc = 6703u;
                }
            }
            if (_pc == 6703u) {
                uint v6704 = (v6657 >> 4u);
                uint v6705 = (v6704 & 3u);
                float v6706 = asfloat(v6130);
                float v6707 = (v6674 * v6706);
                v6711 = asuint(v6707);
                bool v6712 = (0.0f < v6674);
                uint v6713 = (v6657 >> 1u);
                uint v6714 = (v6713 & 1u);
                uint v6715 = (v6198 & 1u);
                uint v6716 = (v6715 | v6705);
                float v6717 = asfloat(v6129);
                float v6718 = (v6674 * v6717);
                v6722 = asuint(v6718);
                uint v6723 = (v6712 ? 254u : 255u);
                v6724 = (v6714 ^ v6723);
                bool v6725 = (1u != v6716);
                if (v6725) {
                    _pc = 6727u;
                } else {
                    v6953 = v5261;
                    v6954 = v5262;
                    v6955 = v5268;
                    v6956 = v5269;
                    v6957 = v6694;
                    v6958 = v6722;
                    v6959 = v6711;
                    v6960 = v6724;
                    v6961 = v6195;
                    v6962 = v6194;
                    _pc = 6952u;
                }
            }
            if (_pc == 6727u) {
                uint v6728 = (v6195 >> 3u);
                v6729 = (0u != v6194);
                uint64_t v6730 = uint64_t(v6728);
                uint64_t v6731 = (v6730 << 6ull);
                uint v6732 = uint(v6731);
                uint64_t v6733 = (v6731 >> 32ull);
                uint v6734 = uint(v6733);
                v6735 = (v6732 + v5211);
                bool v6736 = (v6735 < v6732);
                uint v6737 = (v5222 + v6734);
                uint v6738 = (v6736 ? 1u : 0u);
                v6739 = (v6737 + v6738);
                v6740 = (0u != v6195);
                v6741 = (52u | v6735);
                uint v6742 = (v6741 >> 16u);
                uint v6743 = (v6739 & 255u);
                v6744 = (v6743 << 16u);
                uint v6745 = (v6742 | v6744);
                v6746 = min(v6745, 2097151u);
                uint v6747 = (v6746 << 3u);
                float4 v6748 = float4(asfloat(g_srv_t254.Load2(v6747)), 0.0f, 0.0f);
                float v6749 = v6748.x;
                float v6750 = v6748.y;
                uint v6751 = asuint(v6749);
                v6752 = asuint(v6750);
                v6753 = (v6751 & 2147483647u);
                bool v6754 = (v6753 == 0u);
                if (v6754) {
                    _pc = 6755u;
                } else {
                    _pc = 6759u;
                }
            }
            if (_pc == 6755u) {
                uint v6756 = (v6746 % 4095u);
                uint v6757 = (v6756 + 1u);
                uint v6758 = (v6757 << 2u);
                g_uav_u253.Store(v6758, v6746);
                _pc = 6759u;
            }
            if (_pc == 6759u) {
                uint v6760 = (v29 + v6753);
                v6761 = min(v6760, 2097151u);
                uint v6764 = (v6741 & 65535u);
                uint v6765 = (v6752 + v6764);
                float4 v6766 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6761)).Load(v6765)), 0.0f, 0.0f, 0.0f);
                float v6767 = v6766.x;
                uint v6768 = asuint(v6767);
                v6769 = (16777215u & v6768);
                bool v6770 = (v6740 != true);
                bool v6771 = (v6729 ? v6770 : true);
                if (v6771) {
                    v6848 = 0u;
                    _pc = 6847u;
                } else {
                    _pc = 6772u;
                }
            }
            if (_pc == 6772u) {
                v6773 = (60u | v6735);
                v6774 = (v6194 >> 3u);
                uint v6775 = (v6773 >> 16u);
                uint v6776 = (v6775 | v6744);
                v6777 = min(v6776, 2097151u);
                uint v6778 = (v6777 << 3u);
                float4 v6779 = float4(asfloat(g_srv_t254.Load2(v6778)), 0.0f, 0.0f);
                float v6780 = v6779.x;
                float v6781 = v6779.y;
                uint v6782 = asuint(v6780);
                v6783 = asuint(v6781);
                v6784 = (v6782 & 2147483647u);
                bool v6785 = (v6784 == 0u);
                if (v6785) {
                    _pc = 6786u;
                } else {
                    _pc = 6790u;
                }
            }
            if (_pc == 6786u) {
                uint v6787 = (v6777 % 4095u);
                uint v6788 = (v6787 + 1u);
                uint v6789 = (v6788 << 2u);
                g_uav_u253.Store(v6789, v6777);
                _pc = 6790u;
            }
            if (_pc == 6790u) {
                uint v6791 = (v29 + v6784);
                v6792 = min(v6791, 2097151u);
                uint v6795 = (v6773 & 65535u);
                uint v6796 = (v6783 + v6795);
                float4 v6797 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6792)).Load(v6796)), 0.0f, 0.0f, 0.0f);
                float v6798 = v6797.x;
                uint v6799 = asuint(v6798);
                uint64_t v6800 = uint64_t(v6774);
                uint64_t v6801 = (v6800 << 6ull);
                uint v6802 = uint(v6801);
                uint64_t v6803 = (v6801 >> 32ull);
                uint v6804 = uint(v6803);
                uint64_t v6805 = uint64_t(v6799);
                uint64_t v6806 = (v6805 << 8ull);
                uint v6807 = uint(v6806);
                uint64_t v6808 = (v6806 >> 32ull);
                uint v6809 = uint(v6808);
                uint v6810 = (v6807 + v6802);
                bool v6811 = (v6810 < v6807);
                bool v6812 = (v6740 && v6811);
                bool v6813 = (v6729 && v6812);
                uint v6814 = (v6809 + v6804);
                uint v6815 = (v6813 ? 1u : 0u);
                uint v6816 = (v6814 + v6815);
                v6817 = (48u | v6810);
                uint v6818 = (v6817 >> 16u);
                uint v6819 = (v6816 & 255u);
                uint v6820 = (v6819 << 16u);
                uint v6821 = (v6818 | v6820);
                v6822 = min(v6821, 2097151u);
                uint v6823 = (v6822 << 3u);
                float4 v6824 = float4(asfloat(g_srv_t254.Load2(v6823)), 0.0f, 0.0f);
                float v6825 = v6824.x;
                float v6826 = v6824.y;
                uint v6827 = asuint(v6825);
                v6828 = asuint(v6826);
                v6829 = (v6827 & 2147483647u);
                bool v6830 = (v6829 == 0u);
                if (v6830) {
                    _pc = 6831u;
                } else {
                    _pc = 6835u;
                }
            }
            if (_pc == 6831u) {
                uint v6832 = (v6822 % 4095u);
                uint v6833 = (v6832 + 1u);
                uint v6834 = (v6833 << 2u);
                g_uav_u253.Store(v6834, v6822);
                _pc = 6835u;
            }
            if (_pc == 6835u) {
                uint v6836 = (v29 + v6829);
                v6837 = min(v6836, 2097151u);
                uint v6840 = (v6817 & 65535u);
                uint v6841 = (v6828 + v6840);
                float4 v6842 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6837)).Load(v6841)), 0.0f, 0.0f, 0.0f);
                float v6843 = v6842.x;
                uint v6844 = asuint(v6843);
                v6845 = (v6844 >> 8u);
                v6848 = v6845;
                _pc = 6847u;
            }
            if (_pc == 6847u) {
                uint v6849 = (v6848 + v6769);
                uint v6850 = (v6849 * 116u);
                float4 v6854 = float4(asfloat(heap_bab(v6851).Load(v6850)), 0.0f, 0.0f, 0.0f);
                float v6855 = v6854.x;
                v6856 = asuint(v6855);
                uint v6857 = (4096u & v6856);
                v6858 = (0u == v6857);
                if (v6858) {
                    _pc = 6860u;
                } else {
                    v6930 = v5262;
                    v6931 = v5268;
                    v6932 = v5269;
                    v6933 = v6735;
                    _pc = 6929u;
                }
            }
            if (_pc == 6860u) {
                uint v6861 = (2048u & v6856);
                v6862 = (0u == v6861);
                if (v6862) {
                    _pc = 6864u;
                } else {
                    v6883 = v6735;
                    v6884 = v6739;
                    _pc = 6882u;
                }
            }
            if (_pc == 6864u) {
                uint v6865 = (245760u & v6856);
                bool v6866 = (0u == v6865);
                uint v6867 = (512u & v6856);
                uint v6868 = (v6866 ? v6867 : v6865);
                v6869 = (v6866 ? v5262 : v6739);
                bool v6870 = (0u == v6868);
                bool v6871 = (v6866 && v6870);
                uint v6872 = (v6871 ? 4294967295u : 0u);
                v6873 = (v6866 ? v6872 : v6865);
                if (v6866) {
                    v6880 = v6873;
                    v6881 = v6869;
                    _pc = 6879u;
                } else {
                    _pc = 6874u;
                }
            }
            if (_pc == 6874u) {
                float v6875 = asfloat(v5262);
                bool v6876 = (v6689 < v6875);
                v6877 = (v6876 ? v6694 : v5262);
                v6880 = 0u;
                v6881 = v6877;
                _pc = 6879u;
            }
            if (_pc == 6879u) {
                v6883 = v6880;
                v6884 = v6881;
                _pc = 6882u;
            }
            if (_pc == 6882u) {
                if (v6862) {
                    v6925 = v5268;
                    v6926 = v5269;
                    v6927 = v6883;
                    v6928 = v6884;
                    _pc = 6924u;
                } else {
                    _pc = 6885u;
                }
            }
            if (_pc == 6885u) {
                float v6886 = asfloat(v5269);
                bool v6887 = (v6689 < v6886);
                if (v6887) {
                    _pc = 6889u;
                } else {
                    v6921 = v5268;
                    v6922 = v5269;
                    _pc = 6920u;
                }
            }
            if (_pc == 6889u) {
                v6890 = (48u | v6883);
                uint v6891 = (v6890 >> 16u);
                uint v6892 = (v6884 & 255u);
                uint v6893 = (v6892 << 16u);
                uint v6894 = (v6891 | v6893);
                v6895 = min(v6894, 2097151u);
                uint v6896 = (v6895 << 3u);
                float4 v6897 = float4(asfloat(g_srv_t254.Load2(v6896)), 0.0f, 0.0f);
                float v6898 = v6897.x;
                float v6899 = v6897.y;
                uint v6900 = asuint(v6898);
                v6901 = asuint(v6899);
                v6902 = (v6900 & 2147483647u);
                bool v6903 = (v6902 == 0u);
                if (v6903) {
                    _pc = 6904u;
                } else {
                    _pc = 6908u;
                }
            }
            if (_pc == 6904u) {
                uint v6905 = (v6895 % 4095u);
                uint v6906 = (v6905 + 1u);
                uint v6907 = (v6906 << 2u);
                g_uav_u253.Store(v6907, v6895);
                _pc = 6908u;
            }
            if (_pc == 6908u) {
                uint v6909 = (v29 + v6902);
                v6910 = min(v6909, 2097151u);
                uint v6913 = (v6890 & 65535u);
                uint v6914 = (v6901 + v6913);
                float4 v6915 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v6910)).Load(v6914)), 0.0f, 0.0f, 0.0f);
                float v6916 = v6915.x;
                uint v6917 = asuint(v6916);
                uint v6918 = (1023u & v6917);
                v6919 = (1u + v6918);
                v6921 = v6919;
                v6922 = v6694;
                _pc = 6920u;
            }
            if (_pc == 6920u) {
                v6925 = v6921;
                v6926 = v6922;
                v6927 = 0u;
                v6928 = v5262;
                _pc = 6924u;
            }
            if (_pc == 6924u) {
                v6930 = v6928;
                v6931 = v6925;
                v6932 = v6926;
                v6933 = v6927;
                _pc = 6929u;
            }
            if (_pc == 6929u) {
                bool v6934 = (v6858 != true);
                float v6935 = asfloat(v5261);
                float v6936 = min(v6935, v6689);
                uint v6942 = asuint(v6936);
                v6943 = (v6934 ? v6942 : v5261);
                uint v6944 = (v6934 ? 0u : v6933);
                bool v6945 = (4294967295u == v6944);
                v6946 = (v6945 ? v6711 : v5271);
                v6947 = (v6945 ? v6722 : v5270);
                v6948 = (v6945 ? v6195 : v5273);
                v6949 = (v6945 ? v6194 : v5272);
                v6950 = (v6945 ? v6724 : v5267);
                v6951 = (v6945 ? v6694 : v5263);
                v6953 = v6943;
                v6954 = v6930;
                v6955 = v6931;
                v6956 = v6932;
                v6957 = v6951;
                v6958 = v6947;
                v6959 = v6946;
                v6960 = v6950;
                v6961 = v6948;
                v6962 = v6949;
                _pc = 6952u;
            }
            if (_pc == 6952u) {
                v6965 = v6953;
                v6966 = v6954;
                v6967 = v6957;
                v6968 = v6960;
                v6969 = v6955;
                v6970 = v6956;
                v6971 = v6958;
                v6972 = v6959;
                v6973 = v6962;
                v6974 = v6961;
                v6975 = v6700;
                _pc = 6964u;
            }
            if (_pc == 6964u) {
                uint v6976 = (14u & v6668);
                bool v6977 = (4u == v6976);
                if (v6977) {
                    _pc = 6979u;
                } else {
                    v7056 = v6664;
                    v7057 = v6975;
                    v7058 = v6128;
                    v7059 = v6130;
                    v7060 = 4294967295u;
                    v7061 = 4294967295u;
                    v7062 = 4294967295u;
                    _pc = 7055u;
                }
            }
            if (_pc == 6979u) {
                uint v6980 = (v6128 & 4u);
                uint v6981 = (v6980 | 1u);
                uint v6982 = (v6129 & 4u);
                uint v6983 = (v6982 | 2u);
                uint v6984 = (v6130 << 29u);
                uint v6985 = (v6127 << 29u);
                uint v6986 = (v6981 << 29u);
                uint v6987 = (v6986 | v6128);
                uint v6988 = (v6983 << 29u);
                v6989 = (v6988 | v6129);
                uint v6990 = (v6130 | v6984);
                uint v6991 = (v6990 | 1610612736u);
                uint v6992 = (v6985 & 2147483648u);
                uint v6993 = (v6992 | v6127);
                bool v6994 = (v6987 < v6989);
                uint v6995 = (v6994 ? v6987 : v6989);
                bool v6996 = (v6995 < v6991);
                v6997 = (v6996 ? v6995 : v6991);
                bool v6998 = (v6987 > v6989);
                uint v6999 = (v6998 ? v6987 : v6989);
                bool v7000 = (v6999 < v6991);
                uint v7001 = (v7000 ? v6999 : v6991);
                bool v7002 = (v6995 > v7001);
                v7003 = (v7002 ? v6995 : v7001);
                bool v7004 = (v6999 > v6991);
                v7005 = (v7004 ? v6999 : v6991);
                bool v7006 = (v6993 < v6997);
                v7007 = (v7006 ? v6993 : v6997);
                bool v7008 = (v6993 > v6997);
                v7009 = (v7008 ? v6993 : v6997);
                bool v7010 = (v6664 != v6975);
                if (v7010) {
                    _pc = 7012u;
                } else {
                    v7044 = v7007;
                    v7045 = v6989;
                    v7046 = v6997;
                    v7047 = v7005;
                    v7048 = v7003;
                    v7049 = v7009;
                    _pc = 7043u;
                }
            }
            if (_pc == 7012u) {
                bool v7013 = (v7009 < v7003);
                uint v7014 = (v7013 ? v7009 : v7003);
                bool v7015 = (v7009 > v7003);
                uint v7016 = (v7015 ? v7009 : v7003);
                bool v7017 = (v7016 < v7005);
                uint v7018 = (v7017 ? v7016 : v7005);
                bool v7019 = (v7014 > v7018);
                v7020 = (v7019 ? v7014 : v7018);
                bool v7021 = (v7014 < v7005);
                uint v7022 = (v7021 ? v7014 : v7005);
                bool v7023 = (v7016 > v7005);
                uint v7024 = (v7023 ? v7016 : v7005);
                uint v7025 = (v7007 & 536870911u);
                uint v7026 = (v7025 << 3u);
                uint v7027 = uint(int(v7026) >> int(3u));
                uint v7028 = (v7020 & 536870911u);
                uint v7029 = (v7028 << 3u);
                v7030 = uint(int(v7029) >> int(3u));
                uint v7031 = (v7022 & 536870911u);
                uint v7032 = (v7031 << 3u);
                uint v7033 = uint(int(v7032) >> int(3u));
                bool v7034 = (v7030 == v6664);
                bool v7035 = (v7033 == v6664);
                uint v7036 = (v7034 ? v7024 : 4294967295u);
                bool v7037 = (v7027 == v6664);
                uint v7038 = (v7035 ? v7020 : v7036);
                v7039 = (v7037 ? v7020 : 4294967295u);
                bool v7040 = (v7035 || v7037);
                v7041 = (v7040 ? v7024 : 4294967295u);
                v7042 = (v7037 ? v7022 : v7038);
                v7044 = v7042;
                v7045 = v7020;
                v7046 = v7030;
                v7047 = 4294967295u;
                v7048 = v7039;
                v7049 = v7041;
                _pc = 7043u;
            }
            if (_pc == 7043u) {
                uint v7050 = (v7044 & 536870911u);
                uint v7051 = (v7050 << 3u);
                v7052 = uint(int(v7051) >> int(3u));
                bool v7053 = (int(4294967295u) > int(v7044));
                v7054 = (v7053 ? v7052 : v6975);
                v7056 = v7054;
                v7057 = v7052;
                v7058 = v7045;
                v7059 = v7046;
                v7060 = v7047;
                v7061 = v7048;
                v7062 = v7049;
                _pc = 7055u;
            }
            if (_pc == 7055u) {
                v7064 = v6656;
                v7065 = v6657;
                v7066 = v6965;
                v7067 = v6966;
                v7068 = v6967;
                v7069 = v6194;
                v7070 = v6195;
                v7071 = v6658;
                v7072 = v6968;
                v7073 = v6969;
                v7074 = v6970;
                v7075 = v6971;
                v7076 = v6972;
                v7077 = v6973;
                v7078 = v6974;
                v7079 = v6659;
                v7080 = v6198;
                v7081 = v6199;
                v7082 = v6200;
                v7083 = v6201;
                v7084 = v6660;
                v7085 = v6661;
                v7086 = v6662;
                v7087 = v6663;
                v7088 = v7056;
                v7089 = v6665;
                v7090 = 3u;
                v7091 = v6666;
                v7092 = v7057;
                v7093 = v7058;
                v7094 = v7059;
                v7095 = v7060;
                v7096 = v7061;
                v7097 = v7062;
                _pc = 7063u;
            }
            if (_pc == 7063u) {
                bool v7098 = (3u != v7090);
                if (v7098) {
                    _pc = 7102u; break;
                } else {
                    _pc = 7099u;
                }
            }
            if (_pc == 7099u) {
                v7100 = (v5257 + 1u);
                bool v7101 = (v7100 < 4096u);
                if (v7101) {
                    v5257 = v7100;
                    v5258 = v5292;
                    v5259 = v7064;
                    v5260 = v7065;
                    v5261 = v7066;
                    v5262 = v7067;
                    v5263 = v7068;
                    v5264 = v7069;
                    v5265 = v7070;
                    v5266 = v7071;
                    v5267 = v7072;
                    v5268 = v7073;
                    v5269 = v7074;
                    v5270 = v7075;
                    v5271 = v7076;
                    v5272 = v7077;
                    v5273 = v7078;
                    v5274 = v7079;
                    v5275 = v7080;
                    v5276 = v7081;
                    v5277 = v7082;
                    v5278 = v7083;
                    v5279 = v7084;
                    v5280 = v7085;
                    v5281 = v7086;
                    v5282 = v7087;
                    v5283 = v7088;
                    v5284 = v7089;
                    v5285 = v7091;
                    v5286 = v7092;
                    v5287 = v7093;
                    v5288 = v7094;
                    v5289 = v7095;
                    v5290 = v7096;
                    v5291 = v7097;
                    _pc = 5256u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
    if (_pc == 7102u) {
        v7103 = (4u & v7077);
        v7105 = v7066;
        v7106 = v5292;
        v7107 = v7103;
        v7108 = v7070;
        v7109 = v7072;
        v7110 = v7073;
        v7111 = v7074;
        v7112 = v7075;
        v7113 = v7076;
        v7114 = v7077;
        v7115 = v7078;
        v7116 = v7068;
        v7117 = v5202;
        v7118 = 1u;
        v7119 = v5219;
        v7120 = v5221;
        v7121 = v7084;
        v7122 = v7085;
        v7123 = v7093;
        v7124 = v7094;
        _pc = 7104u;
    }
    if (_pc == 7104u) {
        bool v7125 = (4u > v7107);
        uint v7126 = (v7125 ? 1u : 2u);
        float v7127 = asfloat(v7105);
        v7128 = asfloat(v7116);
        bool v7129 = (v7127 <= v7128);
        v7130 = (v7129 ? 1u : 0u);
        v7131 = (0u != v7114);
        uint v7132 = (v7131 ? v7126 : 0u);
        v7133 = (v520 <= v7106);
        v7134 = (0u != v7132);
        v7135 = (v7134 != true);
        bool v7136 = (v7133 ? false : v7135);
        if (v7136) {
            v7500 = v5175;
            v7501 = v5172;
            v7502 = 4294967295u;
            v7503 = 4294967295u;
            v7504 = 0u;
            v7505 = 0u;
            v7506 = 4294967295u;
            v7507 = 3212836864u;
            v7508 = 0u;
            v7509 = 0u;
            v7510 = 0u;
            v7511 = 0u;
            v7512 = v7108;
            v7513 = v7130;
            v7514 = 4294967295u;
            v7515 = v7118;
            v7516 = v7119;
            v7517 = v7120;
            v7518 = v7121;
            v7519 = v7122;
            v7520 = v7123;
            v7521 = v7124;
            _pc = 7499u;
        } else {
            _pc = 7137u;
        }
    }
    if (_pc == 7137u) {
        uint v7138 = (v7115 >> 3u);
        uint64_t v7139 = uint64_t(v7119);
        uint64_t v7140 = uint64_t(v7120);
        uint64_t v7141 = (v7140 << 32ull);
        uint64_t v7142 = (v7139 | v7141);
        uint64_t v7143 = (v7142 << 8ull);
        v7144 = uint(v7143);
        uint64_t v7145 = (v7143 >> 32ull);
        uint v7146 = uint(v7145);
        uint64_t v7147 = uint64_t(v7138);
        uint64_t v7148 = (v7147 << 6ull);
        v7149 = uint(v7148);
        uint64_t v7150 = (v7148 >> 32ull);
        v7151 = uint(v7150);
        uint v7152 = (255u & v7146);
        v7153 = (v7149 + v7144);
        bool v7154 = (v7153 < v7149);
        bool v7155 = (v7134 && v7154);
        bool v7156 = (v7133 ? v7154 : v7155);
        v7157 = (v7151 + v7152);
        uint v7158 = (v7156 ? 1u : 0u);
        uint v7159 = (v7157 + v7158);
        v7160 = (0u != v7115);
        v7161 = (52u | v7153);
        uint v7162 = (v7161 >> 16u);
        uint v7163 = (v7159 & 255u);
        v7164 = (v7163 << 16u);
        uint v7165 = (v7162 | v7164);
        v7166 = min(v7165, 2097151u);
        uint v7167 = (v7166 << 3u);
        float4 v7168 = float4(asfloat(g_srv_t254.Load2(v7167)), 0.0f, 0.0f);
        float v7169 = v7168.x;
        float v7170 = v7168.y;
        uint v7171 = asuint(v7169);
        v7172 = asuint(v7170);
        v7173 = (v7171 & 2147483647u);
        bool v7174 = (v7173 == 0u);
        if (v7174) {
            _pc = 7175u;
        } else {
            _pc = 7179u;
        }
    }
    if (_pc == 7175u) {
        uint v7176 = (v7166 % 4095u);
        uint v7177 = (v7176 + 1u);
        uint v7178 = (v7177 << 2u);
        g_uav_u253.Store(v7178, v7166);
        _pc = 7179u;
    }
    if (_pc == 7179u) {
        uint v7180 = (v29 + v7173);
        v7181 = min(v7180, 2097151u);
        uint v7184 = (v7161 & 65535u);
        uint v7185 = (v7172 + v7184);
        float4 v7186 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7181)).Load(v7185)), 0.0f, 0.0f, 0.0f);
        float v7187 = v7186.x;
        uint v7188 = asuint(v7187);
        v7189 = (16777215u & v7188);
        bool v7190 = (v7160 != true);
        v7191 = (v7131 ? v7190 : true);
        v7192 = (v7134 ? v7191 : true);
        bool v7193 = (v7133 ? v7191 : v7192);
        if (v7193) {
            v7272 = 0u;
            _pc = 7271u;
        } else {
            _pc = 7194u;
        }
    }
    if (_pc == 7194u) {
        v7195 = (60u | v7153);
        v7196 = (v7114 >> 3u);
        uint v7197 = (v7195 >> 16u);
        uint v7198 = (v7197 | v7164);
        v7199 = min(v7198, 2097151u);
        uint v7200 = (v7199 << 3u);
        float4 v7201 = float4(asfloat(g_srv_t254.Load2(v7200)), 0.0f, 0.0f);
        float v7202 = v7201.x;
        float v7203 = v7201.y;
        uint v7204 = asuint(v7202);
        v7205 = asuint(v7203);
        v7206 = (v7204 & 2147483647u);
        bool v7207 = (v7206 == 0u);
        if (v7207) {
            _pc = 7208u;
        } else {
            _pc = 7212u;
        }
    }
    if (_pc == 7208u) {
        uint v7209 = (v7199 % 4095u);
        uint v7210 = (v7209 + 1u);
        uint v7211 = (v7210 << 2u);
        g_uav_u253.Store(v7211, v7199);
        _pc = 7212u;
    }
    if (_pc == 7212u) {
        uint v7213 = (v29 + v7206);
        v7214 = min(v7213, 2097151u);
        uint v7217 = (v7195 & 65535u);
        uint v7218 = (v7205 + v7217);
        float4 v7219 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7214)).Load(v7218)), 0.0f, 0.0f, 0.0f);
        float v7220 = v7219.x;
        uint v7221 = asuint(v7220);
        uint64_t v7222 = uint64_t(v7196);
        uint64_t v7223 = (v7222 << 6ull);
        uint v7224 = uint(v7223);
        uint64_t v7225 = (v7223 >> 32ull);
        uint v7226 = uint(v7225);
        uint64_t v7227 = uint64_t(v7221);
        uint64_t v7228 = (v7227 << 8ull);
        uint v7229 = uint(v7228);
        uint64_t v7230 = (v7228 >> 32ull);
        uint v7231 = uint(v7230);
        uint v7232 = (v7229 + v7224);
        bool v7233 = (v7232 < v7229);
        bool v7234 = (v7160 && v7233);
        bool v7235 = (v7131 && v7234);
        bool v7236 = (v7134 && v7235);
        bool v7237 = (v7133 ? v7235 : v7236);
        uint v7238 = (v7231 + v7226);
        uint v7239 = (v7237 ? 1u : 0u);
        uint v7240 = (v7238 + v7239);
        v7241 = (48u | v7232);
        uint v7242 = (v7241 >> 16u);
        uint v7243 = (v7240 & 255u);
        uint v7244 = (v7243 << 16u);
        uint v7245 = (v7242 | v7244);
        v7246 = min(v7245, 2097151u);
        uint v7247 = (v7246 << 3u);
        float4 v7248 = float4(asfloat(g_srv_t254.Load2(v7247)), 0.0f, 0.0f);
        float v7249 = v7248.x;
        float v7250 = v7248.y;
        uint v7251 = asuint(v7249);
        v7252 = asuint(v7250);
        v7253 = (v7251 & 2147483647u);
        bool v7254 = (v7253 == 0u);
        if (v7254) {
            _pc = 7255u;
        } else {
            _pc = 7259u;
        }
    }
    if (_pc == 7255u) {
        uint v7256 = (v7246 % 4095u);
        uint v7257 = (v7256 + 1u);
        uint v7258 = (v7257 << 2u);
        g_uav_u253.Store(v7258, v7246);
        _pc = 7259u;
    }
    if (_pc == 7259u) {
        uint v7260 = (v29 + v7253);
        v7261 = min(v7260, 2097151u);
        uint v7264 = (v7241 & 65535u);
        uint v7265 = (v7252 + v7264);
        float4 v7266 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7261)).Load(v7265)), 0.0f, 0.0f, 0.0f);
        float v7267 = v7266.x;
        uint v7268 = asuint(v7267);
        v7269 = (v7268 >> 8u);
        v7272 = v7269;
        _pc = 7271u;
    }
    if (_pc == 7271u) {
        v7273 = (v7272 + v7189);
        v7274 = (v7133 ? 1023u : 0u);
        bool v7275 = (v7133 || v7192);
        if (v7275) {
            v7353 = v7274;
            _pc = 7352u;
        } else {
            _pc = 7276u;
        }
    }
    if (_pc == 7276u) {
        v7277 = (60u | v7153);
        v7278 = (v7114 >> 3u);
        uint v7279 = (v7277 >> 16u);
        uint v7280 = (v7279 | v7164);
        v7281 = min(v7280, 2097151u);
        uint v7282 = (v7281 << 3u);
        float4 v7283 = float4(asfloat(g_srv_t254.Load2(v7282)), 0.0f, 0.0f);
        float v7284 = v7283.x;
        float v7285 = v7283.y;
        uint v7286 = asuint(v7284);
        v7287 = asuint(v7285);
        v7288 = (v7286 & 2147483647u);
        bool v7289 = (v7288 == 0u);
        if (v7289) {
            _pc = 7290u;
        } else {
            _pc = 7294u;
        }
    }
    if (_pc == 7290u) {
        uint v7291 = (v7281 % 4095u);
        uint v7292 = (v7291 + 1u);
        uint v7293 = (v7292 << 2u);
        g_uav_u253.Store(v7293, v7281);
        _pc = 7294u;
    }
    if (_pc == 7294u) {
        uint v7295 = (v29 + v7288);
        v7296 = min(v7295, 2097151u);
        uint v7299 = (v7277 & 65535u);
        uint v7300 = (v7287 + v7299);
        float4 v7301 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7296)).Load(v7300)), 0.0f, 0.0f, 0.0f);
        float v7302 = v7301.x;
        uint v7303 = asuint(v7302);
        uint64_t v7304 = uint64_t(v7278);
        uint64_t v7305 = (v7304 << 6ull);
        uint v7306 = uint(v7305);
        uint64_t v7307 = (v7305 >> 32ull);
        uint v7308 = uint(v7307);
        uint64_t v7309 = uint64_t(v7303);
        uint64_t v7310 = (v7309 << 8ull);
        uint v7311 = uint(v7310);
        uint64_t v7312 = (v7310 >> 32ull);
        uint v7313 = uint(v7312);
        uint v7314 = (v7311 + v7306);
        bool v7315 = (v7314 < v7311);
        bool v7316 = (v7160 && v7315);
        bool v7317 = (v7131 && v7316);
        bool v7318 = (v7134 && v7317);
        uint v7319 = (v7313 + v7308);
        uint v7320 = (v7318 ? 1u : 0u);
        uint v7321 = (v7319 + v7320);
        v7322 = (48u | v7314);
        uint v7323 = (v7322 >> 16u);
        uint v7324 = (v7321 & 255u);
        uint v7325 = (v7324 << 16u);
        uint v7326 = (v7323 | v7325);
        v7327 = min(v7326, 2097151u);
        uint v7328 = (v7327 << 3u);
        float4 v7329 = float4(asfloat(g_srv_t254.Load2(v7328)), 0.0f, 0.0f);
        float v7330 = v7329.x;
        float v7331 = v7329.y;
        uint v7332 = asuint(v7330);
        v7333 = asuint(v7331);
        v7334 = (v7332 & 2147483647u);
        bool v7335 = (v7334 == 0u);
        if (v7335) {
            _pc = 7336u;
        } else {
            _pc = 7340u;
        }
    }
    if (_pc == 7336u) {
        uint v7337 = (v7327 % 4095u);
        uint v7338 = (v7337 + 1u);
        uint v7339 = (v7338 << 2u);
        g_uav_u253.Store(v7339, v7327);
        _pc = 7340u;
    }
    if (_pc == 7340u) {
        uint v7341 = (v29 + v7334);
        v7342 = min(v7341, 2097151u);
        uint v7345 = (v7322 & 65535u);
        uint v7346 = (v7333 + v7345);
        float4 v7347 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7342)).Load(v7346)), 0.0f, 0.0f, 0.0f);
        float v7348 = v7347.x;
        uint v7349 = asuint(v7348);
        v7350 = (v7349 >> 8u);
        v7353 = v7350;
        _pc = 7352u;
    }
    if (_pc == 7352u) {
        v7354 = (7u & v7114);
        bool v7355 = (v7133 || v7135);
        if (v7355) {
            v7488 = 4294967295u;
            v7489 = 4294967295u;
            v7490 = 3212836864u;
            v7491 = 0u;
            v7492 = 0u;
            _pc = 7487u;
        } else {
            _pc = 7356u;
        }
    }
    if (_pc == 7356u) {
        uint v7357 = (112u | v7144);
        v7358 = (v7357 + v7149);
        bool v7359 = (v7358 < v7357);
        uint v7360 = (v7359 ? 1u : 0u);
        uint v7361 = (v7157 + v7360);
        uint v7362 = (v7358 >> 16u);
        uint v7363 = (v7361 & 255u);
        uint v7364 = (v7363 << 16u);
        uint v7365 = (v7362 | v7364);
        v7366 = min(v7365, 2097151u);
        uint v7367 = (v7366 << 3u);
        float4 v7368 = float4(asfloat(g_srv_t254.Load2(v7367)), 0.0f, 0.0f);
        float v7369 = v7368.x;
        float v7370 = v7368.y;
        uint v7371 = asuint(v7369);
        v7372 = asuint(v7370);
        v7373 = (v7371 & 2147483647u);
        bool v7374 = (v7373 == 0u);
        if (v7374) {
            _pc = 7375u;
        } else {
            _pc = 7379u;
        }
    }
    if (_pc == 7375u) {
        uint v7376 = (v7366 % 4095u);
        uint v7377 = (v7376 + 1u);
        uint v7378 = (v7377 << 2u);
        g_uav_u253.Store(v7378, v7366);
        _pc = 7379u;
    }
    if (_pc == 7379u) {
        uint v7380 = (v29 + v7373);
        v7381 = min(v7380, 2097151u);
        uint v7384 = (v7358 & 65535u);
        uint v7385 = (v7372 + v7384);
        float4 v7386 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7381)).Load(v7385)), 0.0f, 0.0f, 0.0f);
        float v7387 = v7386.x;
        uint v7388 = asuint(v7387);
        v7389 = (65535u & v7388);
        if (v7191) {
            v7476 = 4294967295u;
            _pc = 7475u;
        } else {
            _pc = 7390u;
        }
    }
    if (_pc == 7390u) {
        v7391 = (60u | v7153);
        v7392 = (v7114 >> 3u);
        v7393 = (2u > v7354);
        uint v7394 = (v7391 >> 16u);
        uint v7395 = (v7394 | v7164);
        v7396 = min(v7395, 2097151u);
        uint v7397 = (v7396 << 3u);
        float4 v7398 = float4(asfloat(g_srv_t254.Load2(v7397)), 0.0f, 0.0f);
        float v7399 = v7398.x;
        float v7400 = v7398.y;
        uint v7401 = asuint(v7399);
        v7402 = asuint(v7400);
        v7403 = (v7401 & 2147483647u);
        bool v7404 = (v7403 == 0u);
        if (v7404) {
            _pc = 7405u;
        } else {
            _pc = 7409u;
        }
    }
    if (_pc == 7405u) {
        uint v7406 = (v7396 % 4095u);
        uint v7407 = (v7406 + 1u);
        uint v7408 = (v7407 << 2u);
        g_uav_u253.Store(v7408, v7396);
        _pc = 7409u;
    }
    if (_pc == 7409u) {
        uint v7410 = (v29 + v7403);
        v7411 = min(v7410, 2097151u);
        uint v7414 = (v7391 & 65535u);
        uint v7415 = (v7402 + v7414);
        float4 v7416 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7411)).Load(v7415)), 0.0f, 0.0f, 0.0f);
        float v7417 = v7416.x;
        uint v7418 = asuint(v7417);
        uint v7419 = (v7354 << 2u);
        uint v7420 = (v7419 + 52u);
        uint64_t v7421 = uint64_t(v7392);
        uint64_t v7422 = (v7421 << 6ull);
        uint v7423 = uint(v7422);
        uint64_t v7424 = (v7422 >> 32ull);
        uint v7425 = uint(v7424);
        bool v7426 = (v7160 && v7393);
        bool v7427 = (v7131 && v7426);
        uint v7428 = (v7427 ? v7420 : 52u);
        uint v7429 = (v7428 + v7423);
        bool v7430 = (v7429 < v7428);
        bool v7431 = (v7160 && v7430);
        bool v7432 = (v7131 && v7431);
        uint v7433 = (v7432 ? 1u : 0u);
        uint v7434 = (v7425 + v7433);
        uint64_t v7435 = uint64_t(v7418);
        uint64_t v7436 = (v7435 << 8ull);
        uint v7437 = uint(v7436);
        uint64_t v7438 = (v7436 >> 32ull);
        uint v7439 = uint(v7438);
        v7440 = (v7429 + v7437);
        bool v7441 = (v7440 < v7429);
        bool v7442 = (v7160 && v7441);
        bool v7443 = (v7131 && v7442);
        uint v7444 = (v7434 + v7439);
        uint v7445 = (v7443 ? 1u : 0u);
        uint v7446 = (v7444 + v7445);
        uint v7447 = (v7440 >> 16u);
        uint v7448 = (v7446 & 255u);
        uint v7449 = (v7448 << 16u);
        uint v7450 = (v7447 | v7449);
        v7451 = min(v7450, 2097151u);
        uint v7452 = (v7451 << 3u);
        float4 v7453 = float4(asfloat(g_srv_t254.Load2(v7452)), 0.0f, 0.0f);
        float v7454 = v7453.x;
        float v7455 = v7453.y;
        uint v7456 = asuint(v7454);
        v7457 = asuint(v7455);
        v7458 = (v7456 & 2147483647u);
        bool v7459 = (v7458 == 0u);
        if (v7459) {
            _pc = 7460u;
        } else {
            _pc = 7464u;
        }
    }
    if (_pc == 7460u) {
        uint v7461 = (v7451 % 4095u);
        uint v7462 = (v7461 + 1u);
        uint v7463 = (v7462 << 2u);
        g_uav_u253.Store(v7463, v7451);
        _pc = 7464u;
    }
    if (_pc == 7464u) {
        uint v7465 = (v29 + v7458);
        v7466 = min(v7465, 2097151u);
        uint v7469 = (v7440 & 65535u);
        uint v7470 = (v7457 + v7469);
        float4 v7471 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7466)).Load(v7470)), 0.0f, 0.0f, 0.0f);
        float v7472 = v7471.x;
        v7473 = asuint(v7472);
        v7476 = v7473;
        _pc = 7475u;
    }
    if (_pc == 7475u) {
        float v7477 = asfloat(v7111);
        bool v7478 = (v7477 <= v7128);
        float v7479 = asfloat(v7117);
        float v7480 = (asfloat(0x38d1b717u) + v7479);
        v7481 = (v7478 ? v7110 : 0u);
        bool v7482 = (254u == v7109);
        float v7483 = (v7480 + v7128);
        v7484 = asuint(v7483);
        v7485 = (v7482 ? 1u : 0u);
        v7488 = v7389;
        v7489 = v7476;
        v7490 = v7484;
        v7491 = v7485;
        v7492 = v7481;
        _pc = 7487u;
    }
    if (_pc == 7487u) {
        v7500 = v5175;
        v7501 = v5172;
        v7502 = v7353;
        v7503 = v7488;
        v7504 = v7113;
        v7505 = v7118;
        v7506 = v7489;
        v7507 = v7490;
        v7508 = v7491;
        v7509 = v7112;
        v7510 = 1u;
        v7511 = v7492;
        v7512 = v7354;
        v7513 = v7130;
        v7514 = v7273;
        v7515 = v7118;
        v7516 = v7149;
        v7517 = v7151;
        v7518 = v7121;
        v7519 = v7122;
        v7520 = v7123;
        v7521 = v7124;
        _pc = 7499u;
    }
    if (_pc == 7499u) {
        v7522 = (0u == v7510);
        v7523 = (1023u == v7502);
        v7524 = (0u != v7510);
        bool v7525 = (v7523 != true);
        bool v7526 = (v7522 ? false : v7525);
        if (v7526) {
            v9229 = v220;
            v9230 = v7512;
            v9231 = v7513;
            v9232 = v7514;
            v9233 = v7516;
            v9234 = v7517;
            v9235 = v7518;
            v9236 = v7519;
            v9237 = v7521;
            _pc = 9228u;
        } else {
            _pc = 7527u;
        }
    }
    if (_pc == 7527u) {
        bool v7530 = (v225 ? false : true);
        if (v7530) {
            v9219 = 0u;
            v9220 = v7513;
            v9221 = v7514;
            v9222 = v7516;
            v9223 = v7517;
            v9224 = v7518;
            v9225 = v7519;
            v9226 = v7521;
            _pc = 9218u;
        } else {
            _pc = 7531u;
        }
    }
    if (_pc == 7531u) {
        bool v7548 = (v7547 == 0u);
        if (v7548) {
            _pc = 7549u;
        } else {
            _pc = 7553u;
        }
    }
    if (_pc == 7549u) {
        uint v7550 = (v7540 % 4095u);
        uint v7551 = (v7550 + 1u);
        uint v7552 = (v7551 << 2u);
        g_uav_u253.Store(v7552, v7540);
        _pc = 7553u;
    }
    if (_pc == 7553u) {
        float4 v7560 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7555)).Load(v7559)), 0.0f, 0.0f, 0.0f);
        float v7561 = v7560.x;
        v7562 = asuint(v7561);
        uint v7563 = WaveGetLaneIndex();
        uint v7564 = (v7563 & 31u);
        uint v7565 = (v7564 & 31u);
        uint v7566 = (1u << v7565);
        uint v7567 = (v7566 - 1u);
        bool v7568 = (v7564 >= 32u);
        uint v7569 = (v7568 ? 4294967295u : v7567);
        uint v7570 = countbits(v7569);
        v7577 = (v7570 << 2u);
        uint v7578 = (v7577 >> 2u);
        uint v7579 = v7578;
        lds[v7579] = 4294967295u;
        v7581 = 0u;
        v7582 = 0u;
        v7583 = 1176256512u;
        v7584 = 1176256512u;
        v7585 = 0u;
        v7586 = 0u;
        v7587 = 0u;
        v7588 = v7577;
        v7589 = v238;
        v7590 = v367;
        v7591 = v249;
        v7592 = v370;
        v7593 = 0u;
        v7594 = v254;
        v7595 = v7514;
        v7596 = v7515;
        v7597 = v7516;
        v7598 = v7517;
        v7599 = v373;
        v7600 = v7562;
        v7601 = v7576;
        v7602 = 0u;
        v7603 = v7562;
        v7604 = 4294967295u;
        v7605 = 4294967295u;
        v7606 = 4294967295u;
        v7607 = v7520;
        v7608 = v7521;
        _pc = 7580u;
    }
    if (_pc == 7580u) {
        while (true) {
            bool v7609 = (int(1u) > int(v7603));
            if (v7609) {
                _pc = 7611u;
            } else {
                v7855 = v7588;
                v7856 = v7600;
                v7857 = 3u;
                v7858 = v7602;
                v7859 = v7603;
                v7860 = v7607;
                _pc = 7854u;
            }
            if (_pc == 7611u) {
                uint v7612 = (2044u & v7588);
                uint v7613 = (v7588 >> 7u);
                uint v7614 = (v7613 & 4095u);
                uint v7615 = (v7612 >> 2u);
                uint v7616 = v7615;
                InterlockedExchange(lds[v7616], 4294967295u, v7617);
                bool v7618 = (int(0u) < int(v7617));
                uint v7619 = (v7588 >> 20u);
                uint v7620 = (v7618 ? v7619 : v7612);
                uint v7621 = (4294967168u + v7588);
                uint v7622 = (v7618 ? v7621 : v7588);
                uint v7623 = uint(int(v7617) >> int(2u));
                uint v7624 = (v7623 & 1u);
                uint v7625 = (v7624 << 31u);
                uint v7626 = uint(int(v7625) >> int(31u));
                v7627 = (v7618 ? v7626 : v7607);
                bool v7628 = (v7614 == v7620);
                uint v7629 = (v7622 & 524287u);
                v7630 = (v7618 ? v7629 : v7614);
                uint v7631 = (v7627 ^ 4294967295u);
                uint v7632 = (v7627 & v7617);
                uint v7633 = (v7631 & v7600);
                uint v7634 = (v7632 | v7633);
                v7635 = (v7618 ? v7634 : v7600);
                bool v7636 = (v7618 && v7628);
                uint v7637 = (v7636 ? 4u : 3u);
                v7638 = (v7618 ? v7637 : v7612);
                uint v7639 = (v7636 ? v7630 : v7622);
                v7640 = (v7618 ? v7639 : v7588);
                if (v7618) {
                    v7855 = v7640;
                    v7856 = v7635;
                    v7857 = v7638;
                    v7858 = v7602;
                    v7859 = v7617;
                    v7860 = v7627;
                    _pc = 7854u;
                } else {
                    _pc = 7641u;
                }
            }
            if (_pc == 7641u) {
                bool v7642 = (0u != v7630);
                if (v7642) {
                    _pc = 7644u;
                } else {
                    v7855 = v7640;
                    v7856 = v7635;
                    v7857 = 0u;
                    v7858 = v7602;
                    v7859 = v7617;
                    v7860 = v7627;
                    _pc = 7854u;
                }
            }
            if (_pc == 7644u) {
                uint v7645 = (2044u & v7640);
                uint64_t v7646 = uint64_t(v7601);
                uint64_t v7647 = (v7646 << 8ull);
                v7648 = uint(v7647);
                uint64_t v7649 = (v7647 >> 32ull);
                v7650 = uint(v7649);
                v7651 = (262144u | v7645);
                bool v7652 = (0u == v7602);
                if (v7652) {
                    _pc = 7654u;
                } else {
                    v7713 = v7602;
                    v7714 = v7627;
                    _pc = 7712u;
                }
            }
            if (_pc == 7654u) {
                v7655 = (52u | v7648);
                v7656 = (56u | v7648);
                uint v7657 = (v7655 >> 16u);
                uint v7658 = (v7650 & 255u);
                v7659 = (v7658 << 16u);
                uint v7660 = (v7657 | v7659);
                v7661 = min(v7660, 2097151u);
                uint v7662 = (v7661 << 3u);
                float4 v7663 = float4(asfloat(g_srv_t254.Load2(v7662)), 0.0f, 0.0f);
                float v7664 = v7663.x;
                float v7665 = v7663.y;
                uint v7666 = asuint(v7664);
                v7667 = asuint(v7665);
                v7668 = (v7666 & 2147483647u);
                bool v7669 = (v7668 == 0u);
                if (v7669) {
                    _pc = 7670u;
                } else {
                    _pc = 7674u;
                }
            }
            if (_pc == 7670u) {
                uint v7671 = (v7661 % 4095u);
                uint v7672 = (v7671 + 1u);
                uint v7673 = (v7672 << 2u);
                g_uav_u253.Store(v7673, v7661);
                _pc = 7674u;
            }
            if (_pc == 7674u) {
                uint v7675 = (v29 + v7668);
                v7676 = min(v7675, 2097151u);
                uint v7679 = (v7655 & 65535u);
                uint v7680 = (v7667 + v7679);
                float4 v7681 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7676)).Load(v7680)), 0.0f, 0.0f, 0.0f);
                float v7682 = v7681.x;
                v7683 = asuint(v7682);
                uint v7684 = (v7656 >> 16u);
                uint v7685 = (v7684 | v7659);
                v7686 = min(v7685, 2097151u);
                uint v7687 = (v7686 << 3u);
                float4 v7688 = float4(asfloat(g_srv_t254.Load2(v7687)), 0.0f, 0.0f);
                float v7689 = v7688.x;
                float v7690 = v7688.y;
                uint v7691 = asuint(v7689);
                v7692 = asuint(v7690);
                v7693 = (v7691 & 2147483647u);
                bool v7694 = (v7693 == 0u);
                if (v7694) {
                    _pc = 7695u;
                } else {
                    _pc = 7699u;
                }
            }
            if (_pc == 7695u) {
                uint v7696 = (v7686 % 4095u);
                uint v7697 = (v7696 + 1u);
                uint v7698 = (v7697 << 2u);
                g_uav_u253.Store(v7698, v7686);
                _pc = 7699u;
            }
            if (_pc == 7699u) {
                uint v7700 = (v29 + v7693);
                v7701 = min(v7700, 2097151u);
                uint v7704 = (v7656 & 65535u);
                uint v7705 = (v7692 + v7704);
                float4 v7706 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7701)).Load(v7705)), 0.0f, 0.0f, 0.0f);
                float v7707 = v7706.x;
                uint v7708 = asuint(v7707);
                uint v7709 = (v7683 >> 6u);
                uint v7710 = (v7708 >> 2u);
                v7711 = (v7709 - v7710);
                v7713 = v7711;
                v7714 = v7656;
                _pc = 7712u;
            }
            if (_pc == 7712u) {
                uint v7715 = (v7635 >> 3u);
                uint v7716 = (v7715 - v7713);
                uint v7717 = (v7716 << 2u);
                v7718 = (v7717 + v7648);
                bool v7719 = (v7718 < v7717);
                uint v7720 = (v7719 ? 1u : 0u);
                uint v7721 = (v7650 + v7720);
                uint v7722 = (v7718 >> 16u);
                uint v7723 = (v7721 & 255u);
                uint v7724 = (v7723 << 16u);
                uint v7725 = (v7722 | v7724);
                v7726 = min(v7725, 2097151u);
                uint v7727 = (v7726 << 3u);
                float4 v7728 = float4(asfloat(g_srv_t254.Load2(v7727)), 0.0f, 0.0f);
                float v7729 = v7728.x;
                float v7730 = v7728.y;
                uint v7731 = asuint(v7729);
                v7732 = asuint(v7730);
                v7733 = (v7731 & 2147483647u);
                bool v7734 = (v7733 == 0u);
                if (v7734) {
                    _pc = 7735u;
                } else {
                    _pc = 7739u;
                }
            }
            if (_pc == 7735u) {
                uint v7736 = (v7726 % 4095u);
                uint v7737 = (v7736 + 1u);
                uint v7738 = (v7737 << 2u);
                g_uav_u253.Store(v7738, v7726);
                _pc = 7739u;
            }
            if (_pc == 7739u) {
                uint v7740 = (v29 + v7733);
                v7741 = min(v7740, 2097151u);
                uint v7744 = (v7718 & 65535u);
                uint v7745 = (v7732 + v7744);
                float4 v7746 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7741)).Load(v7745)), 0.0f, 0.0f, 0.0f);
                float v7747 = v7746.x;
                v7748 = asuint(v7747);
                bool v7749 = (int(1u) > int(v7748));
                if (v7749) {
                    _pc = 7751u;
                } else {
                    v7855 = v7651;
                    v7856 = v7635;
                    v7857 = 3u;
                    v7858 = v7713;
                    v7859 = v7748;
                    v7860 = v7714;
                    _pc = 7854u;
                }
            }
            if (_pc == 7751u) {
                bool v7752 = (int(0u) < int(v7586));
                if (v7752) {
                    _pc = 7754u;
                } else {
                    v7850 = 0u;
                    v7851 = v7713;
                    v7852 = v7748;
                    _pc = 7849u;
                }
            }
            if (_pc == 7754u) {
                bool v7768 = (v7767 == 0u);
                if (v7768) {
                    _pc = 7769u;
                } else {
                    _pc = 7773u;
                }
            }
            if (_pc == 7769u) {
                uint v7770 = (v7760 % 4095u);
                uint v7771 = (v7770 + 1u);
                uint v7772 = (v7771 << 2u);
                g_uav_u253.Store(v7772, v7760);
                _pc = 7773u;
            }
            if (_pc == 7773u) {
                float4 v7780 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7775)).Load(v7779)), 0.0f, 0.0f, 0.0f);
                float v7781 = v7780.x;
                v7782 = asuint(v7781);
                bool v7793 = (v7792 == 0u);
                if (v7793) {
                    _pc = 7794u;
                } else {
                    _pc = 7798u;
                }
            }
            if (_pc == 7794u) {
                uint v7795 = (v7785 % 4095u);
                uint v7796 = (v7795 + 1u);
                uint v7797 = (v7796 << 2u);
                g_uav_u253.Store(v7797, v7785);
                _pc = 7798u;
            }
            if (_pc == 7798u) {
                float4 v7805 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7800)).Load(v7804)), 0.0f, 0.0f, 0.0f);
                float v7806 = v7805.x;
                v7807 = asuint(v7806);
                uint v7808 = (v7586 >> 3u);
                uint64_t v7809 = uint64_t(v7808);
                uint64_t v7810 = (v7809 << 6ull);
                uint v7811 = uint(v7810);
                uint64_t v7812 = (v7810 >> 32ull);
                uint v7813 = uint(v7812);
                v7814 = (v7757 + v7811);
                bool v7815 = (v7814 < v7757);
                uint v7816 = (v7533 + v7813);
                uint v7817 = (v7815 ? 1u : 0u);
                uint v7818 = (v7816 + v7817);
                uint v7819 = (v7814 >> 16u);
                uint v7820 = (v7818 & 255u);
                uint v7821 = (v7820 << 16u);
                uint v7822 = (v7819 | v7821);
                v7823 = min(v7822, 2097151u);
                uint v7824 = (v7823 << 3u);
                float4 v7825 = float4(asfloat(g_srv_t254.Load2(v7824)), 0.0f, 0.0f);
                float v7826 = v7825.x;
                float v7827 = v7825.y;
                uint v7828 = asuint(v7826);
                v7829 = asuint(v7827);
                v7830 = (v7828 & 2147483647u);
                bool v7831 = (v7830 == 0u);
                if (v7831) {
                    _pc = 7832u;
                } else {
                    _pc = 7836u;
                }
            }
            if (_pc == 7832u) {
                uint v7833 = (v7823 % 4095u);
                uint v7834 = (v7833 + 1u);
                uint v7835 = (v7834 << 2u);
                g_uav_u253.Store(v7835, v7823);
                _pc = 7836u;
            }
            if (_pc == 7836u) {
                uint v7837 = (v29 + v7830);
                v7838 = min(v7837, 2097151u);
                uint v7841 = (v7814 & 65535u);
                uint v7842 = (v7829 + v7841);
                float4 v7843 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7838)).Load(v7842)), 0.0f, 0.0f, 0.0f);
                float v7844 = v7843.x;
                v7845 = asuint(v7844);
                uint v7846 = (v7782 >> 6u);
                uint v7847 = (v7807 >> 2u);
                v7848 = (v7846 - v7847);
                v7850 = 4u;
                v7851 = v7848;
                v7852 = v7845;
                _pc = 7849u;
            }
            if (_pc == 7849u) {
                v7855 = v7651;
                v7856 = v7586;
                v7857 = v7850;
                v7858 = v7851;
                v7859 = v7852;
                v7860 = v7714;
                _pc = 7854u;
            }
            if (_pc == 7854u) {
                v7861 = (v7582 + 1u);
                bool v7862 = (v520 <= v7861);
                uint v7863 = (v7862 ? 1u : 0u);
                uint v7864 = (v7863 & 1u);
                uint v7865 = (v7862 ? 0u : v7857);
                bool v7866 = (1u == v7864);
                v7867 = (v7866 ? 4294967295u : 0u);
                bool v7868 = (4u == v7865);
                v7869 = (v7868 ? v7576 : v7601);
                v7870 = (v7868 ? 3u : v7865);
                v7871 = (v7868 ? v238 : v7589);
                v7872 = (v7868 ? v249 : v7591);
                v7873 = (v7868 ? v254 : v7594);
                v7874 = (v7868 ? v367 : v7590);
                v7875 = (v7868 ? v370 : v7592);
                v7876 = (v7868 ? v373 : v7599);
                v7877 = (v7868 ? 0u : v7586);
                bool v7878 = (3u == v7870);
                if (v7878) {
                    _pc = 7880u;
                } else {
                    v9132 = v7583;
                    v9133 = v7584;
                    v9134 = v7585;
                    v9135 = v7877;
                    v9136 = v7587;
                    v9137 = v7855;
                    v9138 = v7871;
                    v9139 = v7874;
                    v9140 = v7872;
                    v9141 = v7875;
                    v9142 = v7593;
                    v9143 = v7873;
                    v9144 = v7595;
                    v9145 = v7596;
                    v9146 = v7597;
                    v9147 = v7598;
                    v9148 = v7876;
                    v9149 = v7856;
                    v9150 = v7869;
                    v9151 = v7870;
                    v9152 = v7858;
                    v9153 = v7859;
                    v9154 = v7604;
                    v9155 = v7605;
                    v9156 = v7606;
                    v9157 = v7860;
                    v9158 = v7608;
                    _pc = 9131u;
                }
            }
            if (_pc == 7880u) {
                v7881 = asfloat(v7871);
                v7882 = (1.0f / v7881);
                uint v7883 = reversebits(1u);
                v7884 = uint64_t(v7869);
                uint64_t v7885 = (v7884 << 5ull);
                uint v7886 = uint(v7885);
                uint64_t v7887 = (v7885 >> 32ull);
                uint v7888 = uint(v7887);
                v7889 = asfloat(v7872);
                v7890 = (1.0f / v7889);
                v7891 = (6u & v7859);
                v7892 = asfloat(v7873);
                v7893 = (1.0f / v7892);
                v7894 = (v7886 + v7859);
                bool v7895 = (v7894 < v7886);
                uint v7896 = (v7895 ? 1u : 0u);
                uint v7897 = (v7888 + v7896);
                v7898 = asfloat(v7583);
                v7899 = asfloat(v7874);
                v7900 = asfloat(v7875);
                v7901 = asfloat(v7876);
                uint v7902 = (v7883 & 255u);
                uint64_t v7903 = uint64_t(v7902);
                uint64_t v7904 = (v7903 << 32ull);
                uint64_t v7905 = (v7904 << 8ull);
                uint64_t v7906 = uint64_t(v7894);
                uint64_t v7907 = uint64_t(v7897);
                uint64_t v7908 = (v7907 << 32ull);
                uint64_t v7909 = (v7906 | v7908);
                uint64_t v7910 = (v7909 >> 3ull);
                uint64_t v7911 = (v7910 << 6ull);
                uint64_t v7912 = (v7905 + v7911);
                v7913 = uint(v7912);
                uint64_t v7914 = (v7912 >> 32ull);
                v7915 = uint(v7914);
                uint v7916 = (v7913 >> 16u);
                uint v7917 = (v7915 & 255u);
                uint v7918 = (v7917 << 16u);
                uint v7919 = (v7916 | v7918);
                v7920 = min(v7919, 2097151u);
                uint v7921 = (v7920 << 3u);
                float4 v7922 = float4(asfloat(g_srv_t254.Load2(v7921)), 0.0f, 0.0f);
                float v7923 = v7922.x;
                float v7924 = v7922.y;
                uint v7925 = asuint(v7923);
                v7926 = asuint(v7924);
                v7927 = (v7925 & 2147483647u);
                bool v7928 = (v7927 == 0u);
                if (v7928) {
                    _pc = 7929u;
                } else {
                    _pc = 7933u;
                }
            }
            if (_pc == 7929u) {
                uint v7930 = (v7920 % 4095u);
                uint v7931 = (v7930 + 1u);
                uint v7932 = (v7931 << 2u);
                g_uav_u253.Store(v7932, v7920);
                _pc = 7933u;
            }
            if (_pc == 7933u) {
                v7934 = (v7927 != 0u);
                uint v7935 = (v29 + v7927);
                v7936 = min(v7935, 2097151u);
                uint v7939 = (v7913 & 65535u);
                v7940 = (v7926 + v7939);
                v7941 = (v7894 & 7u);
                uint v7942 = (v7894 & 6u);
                bool v7943 = (v7942 == 4u);
                v7944 = (v7941 < 4u);
                if (v7943) {
                    _pc = 8106u;
                } else {
                    _pc = 7945u;
                }
            }
            if (_pc == 7945u) {
                if (v7944) {
                    _pc = 7946u;
                } else {
                    v8448 = 2139095040u;
                    v8449 = 1065353216u;
                    v8450 = 0u;
                    v8451 = 0u;
                    _pc = 8447u;
                }
            }
            if (_pc == 8106u) {
                float4 v8107 = asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load4(v7940));
                float v8108 = v8107.x;
                v8109 = asuint(v8108);
                float v8110 = v8107.y;
                v8111 = asuint(v8110);
                float v8112 = v8107.z;
                v8113 = asuint(v8112);
                float v8114 = v8107.w;
                v8115 = asuint(v8114);
                bool v8116 = (v7941 == 5u);
                if (v8116) {
                    _pc = 8184u;
                } else {
                    _pc = 8117u;
                }
            }
            if (_pc == 7946u) {
                uint v7947 = (v7940 + 60u);
                float4 v7948 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load(v7947)), 0.0f, 0.0f, 0.0f);
                float v7949 = v7948.x;
                uint v7950 = asuint(v7949);
                uint v7951 = (v7941 << 3u);
                uint v7952 = (v7950 >> v7951);
                uint v7953 = (v7952 & 3u);
                uint v7954 = (v7952 >> 2u);
                uint v7955 = (v7954 & 3u);
                uint v7956 = (3u - v7953);
                uint v7957 = (v7956 - v7955);
                uint v7958 = (v7957 & 3u);
                bool v7959 = (v7941 == 0u);
                bool v7960 = (v7941 == 1u);
                bool v7961 = (v7941 == 2u);
                uint v7962 = (v7961 ? 1074u : 66u);
                uint v7963 = (v7960 ? 561u : v7962);
                uint v7964 = (v7959 ? 528u : v7963);
                uint v7965 = (v7958 << 2u);
                uint v7966 = (v7964 >> v7965);
                uint v7967 = (v7966 & 15u);
                uint v7968 = (v7967 * 12u);
                uint v7969 = (v7940 + v7968);
                float4 v7970 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load3(v7969)), 0.0f);
                float v7971 = v7970.x;
                float v7972 = v7970.y;
                float v7973 = v7970.z;
                float v7974 = (v7971 - v7899);
                float v7975 = (v7972 - v7900);
                float v7976 = (v7973 - v7901);
                uint v7977 = (v7953 << 2u);
                uint v7978 = (v7964 >> v7977);
                uint v7979 = (v7978 & 15u);
                uint v7980 = (v7979 * 12u);
                uint v7981 = (v7940 + v7980);
                float4 v7982 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load3(v7981)), 0.0f);
                float v7983 = v7982.x;
                float v7984 = v7982.y;
                float v7985 = v7982.z;
                float v7986 = (v7983 - v7899);
                float v7987 = (v7984 - v7900);
                float v7988 = (v7985 - v7901);
                uint v7989 = (v7955 << 2u);
                uint v7990 = (v7964 >> v7989);
                uint v7991 = (v7990 & 15u);
                uint v7992 = (v7991 * 12u);
                uint v7993 = (v7940 + v7992);
                float4 v7994 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load3(v7993)), 0.0f);
                float v7995 = v7994.x;
                float v7996 = v7994.y;
                float v7997 = v7994.z;
                float v7998 = (v7995 - v7899);
                float v7999 = (v7996 - v7900);
                float v8000 = (v7997 - v7901);
                float v8001 = abs(v7881);
                float v8002 = abs(v7889);
                float v8003 = abs(v7892);
                bool v8004 = (v8001 >= v8002);
                bool v8005 = (v8001 >= v8003);
                bool v8006 = (v8002 >= v8003);
                bool v8007 = (v8004 && v8005);
                bool v8008 = (v8004 != true);
                bool v8009 = (v8008 && v8006);
                float v8010 = (v8009 ? v7889 : v7892);
                float v8011 = (v8007 ? v7881 : v8010);
                bool v8012 = (v8011 < 0.0f);
                float v8013 = (v8009 ? v7892 : v7881);
                float v8014 = (v8007 ? v7889 : v8013);
                float v8015 = (v8009 ? v7881 : v7889);
                float v8016 = (v8007 ? v7892 : v8015);
                float v8017 = (v8012 ? v8016 : v8014);
                float v8018 = (v8012 ? v8014 : v8016);
                float v8019 = (v8009 ? v7890 : v7893);
                float v8020 = (v8007 ? v7882 : v8019);
                float v8021 = (v8017 * v8020);
                float v8022 = (v8018 * v8020);
                float v8023 = (v8009 ? v7976 : v7974);
                float v8024 = (v8007 ? v7975 : v8023);
                float v8025 = (v8009 ? v7974 : v7975);
                float v8026 = (v8007 ? v7976 : v8025);
                float v8027 = (v8012 ? v8026 : v8024);
                float v8028 = (v8012 ? v8024 : v8026);
                float v8029 = (v8009 ? v7975 : v7976);
                float v8030 = (v8007 ? v7974 : v8029);
                float v8031 = (v8021 * v8030);
                float v8032 = (v8027 - v8031);
                float v8033 = (v8022 * v8030);
                float v8034 = (v8028 - v8033);
                float v8035 = (v8020 * v8030);
                float v8036 = (v8009 ? v7988 : v7986);
                float v8037 = (v8007 ? v7987 : v8036);
                float v8038 = (v8009 ? v7986 : v7987);
                float v8039 = (v8007 ? v7988 : v8038);
                float v8040 = (v8012 ? v8039 : v8037);
                float v8041 = (v8012 ? v8037 : v8039);
                float v8042 = (v8009 ? v7987 : v7988);
                float v8043 = (v8007 ? v7986 : v8042);
                float v8044 = (v8021 * v8043);
                float v8045 = (v8040 - v8044);
                float v8046 = (v8022 * v8043);
                float v8047 = (v8041 - v8046);
                float v8048 = (v8020 * v8043);
                float v8049 = (v8009 ? v8000 : v7998);
                float v8050 = (v8007 ? v7999 : v8049);
                float v8051 = (v8009 ? v7998 : v7999);
                float v8052 = (v8007 ? v8000 : v8051);
                float v8053 = (v8012 ? v8052 : v8050);
                float v8054 = (v8012 ? v8050 : v8052);
                float v8055 = (v8009 ? v7999 : v8000);
                float v8056 = (v8007 ? v7998 : v8055);
                float v8057 = (v8021 * v8056);
                float v8058 = (v8053 - v8057);
                float v8059 = (v8022 * v8056);
                float v8060 = (v8054 - v8059);
                float v8061 = (v8020 * v8056);
                float v8062 = (v8058 * v8047);
                float v8063 = (v8060 * v8045);
                float v8064 = (v8062 - v8063);
                float v8065 = (v8032 * v8060);
                float v8066 = (v8034 * v8058);
                float v8067 = (v8065 - v8066);
                float v8068 = (v8045 * v8034);
                float v8069 = (v8047 * v8032);
                float v8070 = (v8068 - v8069);
                bool v8071 = (v8064 < 0.0f);
                bool v8072 = (v8067 < 0.0f);
                bool v8073 = (v8070 < 0.0f);
                bool v8074 = (v8071 || v8072);
                bool v8075 = (v8074 || v8073);
                bool v8076 = (v8064 > 0.0f);
                bool v8077 = (v8067 > 0.0f);
                bool v8078 = (v8070 > 0.0f);
                bool v8079 = (v8076 || v8077);
                bool v8080 = (v8079 || v8078);
                bool v8081 = (v8075 && v8080);
                bool v8082 = (v8081 != true);
                float v8083 = (v8067 + v8070);
                float v8084 = (v8064 + v8083);
                float v8085 = (v8064 * v8035);
                float v8086 = (v8067 * v8048);
                float v8087 = (v8085 + v8086);
                float v8088 = (v8070 * v8061);
                float v8089 = (v8087 + v8088);
                bool v8090 = (v8084 > 0.0f);
                bool v8091 = (v8089 >= 0.0f);
                bool v8092 = (v8090 && v8091);
                bool v8093 = (v8084 < 0.0f);
                bool v8094 = (v8089 <= 0.0f);
                bool v8095 = (v8093 && v8094);
                bool v8096 = (v8092 || v8095);
                bool v8097 = (v8082 && v8096);
                float v8098 = (v8097 ? v8089 : asfloat(0x7f800000u));
                v8099 = asuint(v8098);
                float v8100 = (v8097 ? v8084 : 1.0f);
                v8101 = asuint(v8100);
                float v8102 = (v8097 ? v8067 : 0.0f);
                v8103 = asuint(v8102);
                float v8104 = (v8097 ? v8070 : 0.0f);
                v8105 = asuint(v8104);
                v8448 = v8099;
                v8449 = v8101;
                v8450 = v8103;
                v8451 = v8105;
                _pc = 8447u;
            }
            if (_pc == 8117u) {
                uint v8118 = (v7940 + 16u);
                float4 v8119 = asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load4(v8118));
                float v8120 = v8119.x;
                uint v8121 = asuint(v8120);
                float v8122 = v8119.y;
                uint v8123 = asuint(v8122);
                float v8124 = v8119.z;
                uint v8125 = asuint(v8124);
                float v8126 = v8119.w;
                uint v8127 = asuint(v8126);
                uint v8128 = (v7940 + 32u);
                float4 v8129 = asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load4(v8128));
                float v8130 = v8129.x;
                uint v8131 = asuint(v8130);
                float v8132 = v8129.y;
                uint v8133 = asuint(v8132);
                float v8134 = v8129.z;
                uint v8135 = asuint(v8134);
                float v8136 = v8129.w;
                uint v8137 = asuint(v8136);
                uint v8138 = (v7940 + 48u);
                float4 v8139 = asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load4(v8138));
                float v8140 = v8139.x;
                uint v8141 = asuint(v8140);
                float v8142 = v8139.y;
                uint v8143 = asuint(v8142);
                float v8144 = v8139.z;
                uint v8145 = asuint(v8144);
                float v8146 = v8139.w;
                uint v8147 = asuint(v8146);
                v8148 = f16tof32(v8121);
                uint v8149 = (v8121 >> 16u);
                v8150 = f16tof32(v8149);
                v8151 = f16tof32(v8123);
                uint v8152 = (v8123 >> 16u);
                v8153 = f16tof32(v8152);
                v8154 = f16tof32(v8125);
                uint v8155 = (v8125 >> 16u);
                v8156 = f16tof32(v8155);
                v8157 = f16tof32(v8127);
                uint v8158 = (v8127 >> 16u);
                v8159 = f16tof32(v8158);
                v8160 = f16tof32(v8131);
                uint v8161 = (v8131 >> 16u);
                v8162 = f16tof32(v8161);
                v8163 = f16tof32(v8133);
                uint v8164 = (v8133 >> 16u);
                v8165 = f16tof32(v8164);
                v8166 = f16tof32(v8135);
                uint v8167 = (v8135 >> 16u);
                v8168 = f16tof32(v8167);
                v8169 = f16tof32(v8137);
                uint v8170 = (v8137 >> 16u);
                v8171 = f16tof32(v8170);
                v8172 = f16tof32(v8141);
                uint v8173 = (v8141 >> 16u);
                v8174 = f16tof32(v8173);
                v8175 = f16tof32(v8143);
                uint v8176 = (v8143 >> 16u);
                v8177 = f16tof32(v8176);
                v8178 = f16tof32(v8145);
                uint v8179 = (v8145 >> 16u);
                v8180 = f16tof32(v8179);
                v8181 = f16tof32(v8147);
                uint v8182 = (v8147 >> 16u);
                v8183 = f16tof32(v8182);
                v8250 = v7934;
                v8251 = v8148;
                v8252 = v8150;
                v8253 = v8151;
                v8254 = v8153;
                v8255 = v8154;
                v8256 = v8156;
                v8257 = v8157;
                v8258 = v8159;
                v8259 = v8160;
                v8260 = v8162;
                v8261 = v8163;
                v8262 = v8165;
                v8263 = v8166;
                v8264 = v8168;
                v8265 = v8169;
                v8266 = v8171;
                v8267 = v8172;
                v8268 = v8174;
                v8269 = v8175;
                v8270 = v8177;
                v8271 = v8178;
                v8272 = v8180;
                v8273 = v8181;
                v8274 = v8183;
                _pc = 8249u;
            }
            if (_pc == 8184u) {
                uint v8185 = (v7940 + 16u);
                float4 v8186 = asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load4(v8185));
                v8187 = v8186.x;
                v8188 = v8186.y;
                v8189 = v8186.z;
                v8190 = v8186.w;
                uint v8191 = (v7940 + 32u);
                float4 v8192 = asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load4(v8191));
                v8193 = v8192.x;
                v8194 = v8192.y;
                v8195 = v8192.z;
                v8196 = v8192.w;
                uint v8197 = (v7940 + 48u);
                float4 v8198 = asfloat(heap_rwbab(NonUniformResourceIndex(v7936)).Load4(v8197));
                v8199 = v8198.x;
                v8200 = v8198.y;
                v8201 = v8198.z;
                v8202 = v8198.w;
                v8203 = (v7913 + 64u);
                bool v8204 = (v8203 < v7913);
                uint v8205 = (v8204 ? 1u : 0u);
                uint v8206 = (v7915 + v8205);
                uint v8207 = (v8203 >> 16u);
                uint v8208 = (v8206 & 255u);
                uint v8209 = (v8208 << 16u);
                uint v8210 = (v8207 | v8209);
                v8211 = min(v8210, 2097151u);
                uint v8212 = (v8211 << 3u);
                float4 v8213 = float4(asfloat(g_srv_t254.Load2(v8212)), 0.0f, 0.0f);
                float v8214 = v8213.x;
                float v8215 = v8213.y;
                uint v8216 = asuint(v8214);
                v8217 = asuint(v8215);
                v8218 = (v8216 & 2147483647u);
                bool v8219 = (v8218 == 0u);
                if (v8219) {
                    _pc = 8220u;
                } else {
                    _pc = 8224u;
                }
            }
            if (_pc == 8220u) {
                uint v8221 = (v8211 % 4095u);
                uint v8222 = (v8221 + 1u);
                uint v8223 = (v8222 << 2u);
                g_uav_u253.Store(v8223, v8211);
                _pc = 8224u;
            }
            if (_pc == 8224u) {
                v8225 = (v8218 != 0u);
                uint v8226 = (v29 + v8218);
                v8227 = min(v8226, 2097151u);
                uint v8230 = (v8203 & 65535u);
                uint v8231 = (v8217 + v8230);
                float4 v8232 = asfloat(heap_rwbab(NonUniformResourceIndex(v8227)).Load4(v8231));
                v8233 = v8232.x;
                v8234 = v8232.y;
                v8235 = v8232.z;
                v8236 = v8232.w;
                uint v8237 = (v8231 + 16u);
                float4 v8238 = asfloat(heap_rwbab(NonUniformResourceIndex(v8227)).Load4(v8237));
                v8239 = v8238.x;
                v8240 = v8238.y;
                v8241 = v8238.z;
                v8242 = v8238.w;
                uint v8243 = (v8231 + 32u);
                float4 v8244 = asfloat(heap_rwbab(NonUniformResourceIndex(v8227)).Load4(v8243));
                v8245 = v8244.x;
                v8246 = v8244.y;
                v8247 = v8244.z;
                v8248 = v8244.w;
                v8250 = v8225;
                v8251 = v8187;
                v8252 = v8188;
                v8253 = v8189;
                v8254 = v8190;
                v8255 = v8193;
                v8256 = v8194;
                v8257 = v8195;
                v8258 = v8196;
                v8259 = v8199;
                v8260 = v8200;
                v8261 = v8201;
                v8262 = v8202;
                v8263 = v8233;
                v8264 = v8234;
                v8265 = v8235;
                v8266 = v8236;
                v8267 = v8239;
                v8268 = v8240;
                v8269 = v8241;
                v8270 = v8242;
                v8271 = v8245;
                v8272 = v8246;
                v8273 = v8247;
                v8274 = v8248;
                _pc = 8249u;
            }
            if (_pc == 8249u) {
                bool v8275 = (v7934 && v8250);
                float v8276 = max(v7882, asfloat(0xff7fffffu));
                float v8277 = min(v8276, asfloat(0x7f7fffffu));
                float v8278 = max(v7890, asfloat(0xff7fffffu));
                float v8279 = min(v8278, asfloat(0x7f7fffffu));
                float v8280 = max(v7893, asfloat(0xff7fffffu));
                float v8281 = min(v8280, asfloat(0x7f7fffffu));
                float v8282 = (v8251 - v7899);
                float v8283 = (v8282 * v8277);
                float v8284 = (v8254 - v7899);
                float v8285 = (v8284 * v8277);
                float v8286 = min(v8283, v8285);
                float v8287 = max(v8283, v8285);
                float v8288 = (v8252 - v7900);
                float v8289 = (v8288 * v8279);
                float v8290 = (v8255 - v7900);
                float v8291 = (v8290 * v8279);
                float v8292 = min(v8289, v8291);
                float v8293 = max(v8289, v8291);
                float v8294 = (v8253 - v7901);
                float v8295 = (v8294 * v8281);
                float v8296 = (v8256 - v7901);
                float v8297 = (v8296 * v8281);
                float v8298 = min(v8295, v8297);
                float v8299 = max(v8295, v8297);
                float v8300 = max(v8286, v8292);
                float v8301 = max(v8300, v8298);
                float v8302 = min(v8287, v8293);
                float v8303 = min(v8302, v8299);
                float v8304 = max(v8301, 0.0f);
                bool v8305 = (v8303 >= v8304);
                bool v8306 = (v8301 < v7898);
                uint v8307 = asuint(v8251);
                uint v8308 = (v8307 & 2147483647u);
                bool v8309 = (v8308 > 2139095040u);
                bool v8310 = (v8309 != true);
                bool v8311 = (v8305 && v8306);
                bool v8312 = (v8311 && v8310);
                bool v8313 = (v8109 != 4294967295u);
                bool v8314 = (v8312 && v8313);
                bool v8315 = (v8314 && v7934);
                uint v8316 = (v8315 ? v8109 : 4294967295u);
                float v8317 = (v8315 ? v8301 : asfloat(0x7f800000u));
                float v8318 = (v8257 - v7899);
                float v8319 = (v8318 * v8277);
                float v8320 = (v8260 - v7899);
                float v8321 = (v8320 * v8277);
                float v8322 = min(v8319, v8321);
                float v8323 = max(v8319, v8321);
                float v8324 = (v8258 - v7900);
                float v8325 = (v8324 * v8279);
                float v8326 = (v8261 - v7900);
                float v8327 = (v8326 * v8279);
                float v8328 = min(v8325, v8327);
                float v8329 = max(v8325, v8327);
                float v8330 = (v8259 - v7901);
                float v8331 = (v8330 * v8281);
                float v8332 = (v8262 - v7901);
                float v8333 = (v8332 * v8281);
                float v8334 = min(v8331, v8333);
                float v8335 = max(v8331, v8333);
                float v8336 = max(v8322, v8328);
                float v8337 = max(v8336, v8334);
                float v8338 = min(v8323, v8329);
                float v8339 = min(v8338, v8335);
                float v8340 = max(v8337, 0.0f);
                bool v8341 = (v8339 >= v8340);
                bool v8342 = (v8337 < v7898);
                uint v8343 = asuint(v8257);
                uint v8344 = (v8343 & 2147483647u);
                bool v8345 = (v8344 > 2139095040u);
                bool v8346 = (v8345 != true);
                bool v8347 = (v8341 && v8342);
                bool v8348 = (v8347 && v8346);
                bool v8349 = (v8111 != 4294967295u);
                bool v8350 = (v8348 && v8349);
                bool v8351 = (v8350 && v7934);
                uint v8352 = (v8351 ? v8111 : 4294967295u);
                float v8353 = (v8351 ? v8337 : asfloat(0x7f800000u));
                float v8354 = (v8263 - v7899);
                float v8355 = (v8354 * v8277);
                float v8356 = (v8266 - v7899);
                float v8357 = (v8356 * v8277);
                float v8358 = min(v8355, v8357);
                float v8359 = max(v8355, v8357);
                float v8360 = (v8264 - v7900);
                float v8361 = (v8360 * v8279);
                float v8362 = (v8267 - v7900);
                float v8363 = (v8362 * v8279);
                float v8364 = min(v8361, v8363);
                float v8365 = max(v8361, v8363);
                float v8366 = (v8265 - v7901);
                float v8367 = (v8366 * v8281);
                float v8368 = (v8268 - v7901);
                float v8369 = (v8368 * v8281);
                float v8370 = min(v8367, v8369);
                float v8371 = max(v8367, v8369);
                float v8372 = max(v8358, v8364);
                float v8373 = max(v8372, v8370);
                float v8374 = min(v8359, v8365);
                float v8375 = min(v8374, v8371);
                float v8376 = max(v8373, 0.0f);
                bool v8377 = (v8375 >= v8376);
                bool v8378 = (v8373 < v7898);
                uint v8379 = asuint(v8263);
                uint v8380 = (v8379 & 2147483647u);
                bool v8381 = (v8380 > 2139095040u);
                bool v8382 = (v8381 != true);
                bool v8383 = (v8377 && v8378);
                bool v8384 = (v8383 && v8382);
                bool v8385 = (v8113 != 4294967295u);
                bool v8386 = (v8384 && v8385);
                bool v8387 = (v8386 && v8275);
                uint v8388 = (v8387 ? v8113 : 4294967295u);
                float v8389 = (v8387 ? v8373 : asfloat(0x7f800000u));
                float v8390 = (v8269 - v7899);
                float v8391 = (v8390 * v8277);
                float v8392 = (v8272 - v7899);
                float v8393 = (v8392 * v8277);
                float v8394 = min(v8391, v8393);
                float v8395 = max(v8391, v8393);
                float v8396 = (v8270 - v7900);
                float v8397 = (v8396 * v8279);
                float v8398 = (v8273 - v7900);
                float v8399 = (v8398 * v8279);
                float v8400 = min(v8397, v8399);
                float v8401 = max(v8397, v8399);
                float v8402 = (v8271 - v7901);
                float v8403 = (v8402 * v8281);
                float v8404 = (v8274 - v7901);
                float v8405 = (v8404 * v8281);
                float v8406 = min(v8403, v8405);
                float v8407 = max(v8403, v8405);
                float v8408 = max(v8394, v8400);
                float v8409 = max(v8408, v8406);
                float v8410 = min(v8395, v8401);
                float v8411 = min(v8410, v8407);
                float v8412 = max(v8409, 0.0f);
                bool v8413 = (v8411 >= v8412);
                bool v8414 = (v8409 < v7898);
                uint v8415 = asuint(v8269);
                uint v8416 = (v8415 & 2147483647u);
                bool v8417 = (v8416 > 2139095040u);
                bool v8418 = (v8417 != true);
                bool v8419 = (v8413 && v8414);
                bool v8420 = (v8419 && v8418);
                bool v8421 = (v8115 != 4294967295u);
                bool v8422 = (v8420 && v8421);
                bool v8423 = (v8422 && v8275);
                uint v8424 = (v8423 ? v8115 : 4294967295u);
                float v8425 = (v8423 ? v8409 : asfloat(0x7f800000u));
                bool v8426 = (v8353 < v8317);
                float v8427 = (v8426 ? v8353 : v8317);
                float v8428 = (v8426 ? v8317 : v8353);
                uint v8429 = (v8426 ? v8352 : v8316);
                uint v8430 = (v8426 ? v8316 : v8352);
                bool v8431 = (v8425 < v8389);
                float v8432 = (v8431 ? v8425 : v8389);
                float v8433 = (v8431 ? v8389 : v8425);
                uint v8434 = (v8431 ? v8424 : v8388);
                uint v8435 = (v8431 ? v8388 : v8424);
                bool v8436 = (v8432 < v8427);
                float v8437 = (v8436 ? v8427 : v8432);
                v8438 = (v8436 ? v8434 : v8429);
                uint v8439 = (v8436 ? v8429 : v8434);
                bool v8440 = (v8433 < v8428);
                float v8441 = (v8440 ? v8433 : v8428);
                uint v8442 = (v8440 ? v8435 : v8430);
                v8443 = (v8440 ? v8430 : v8435);
                bool v8444 = (v8437 < v8441);
                v8445 = (v8444 ? v8439 : v8442);
                v8446 = (v8444 ? v8442 : v8439);
                v8448 = v8438;
                v8449 = v8445;
                v8450 = v8446;
                v8451 = v8443;
                _pc = 8447u;
            }
            if (_pc == 8447u) {
                v8452 = (7u & v7859);
                bool v8453 = (4u != v7891);
                if (v8453) {
                    _pc = 8455u;
                } else {
                    v8515 = v7585;
                    v8516 = v7877;
                    v8517 = v7871;
                    v8518 = v7874;
                    v8519 = v7872;
                    v8520 = v7875;
                    v8521 = v7873;
                    v8522 = v7595;
                    v8523 = v7596;
                    v8524 = v7597;
                    v8525 = v7598;
                    v8526 = v7876;
                    _pc = 8514u;
                }
            }
            if (_pc == 8455u) {
                uint v8456 = (v7859 >> 3u);
                uint64_t v8457 = (v7884 << 8ull);
                uint v8458 = uint(v8457);
                uint64_t v8459 = (v8457 >> 32ull);
                uint v8460 = uint(v8459);
                uint64_t v8461 = uint64_t(v8456);
                uint64_t v8462 = (v8461 << 6ull);
                uint v8463 = uint(v8462);
                uint64_t v8464 = (v8462 >> 32ull);
                uint v8465 = uint(v8464);
                uint v8466 = (v8458 + v8463);
                bool v8467 = (v8466 < v8458);
                uint v8468 = (v8460 + v8465);
                uint v8469 = (v8467 ? 1u : 0u);
                uint v8470 = (v8468 + v8469);
                v8471 = (6u == v8452);
                v8472 = (48u | v8466);
                v8473 = (v8471 ? v238 : v7871);
                v8474 = (v8471 ? v249 : v7872);
                uint v8475 = (v8472 >> 16u);
                uint v8476 = (v8470 & 255u);
                uint v8477 = (v8476 << 16u);
                uint v8478 = (v8475 | v8477);
                v8479 = min(v8478, 2097151u);
                uint v8480 = (v8479 << 3u);
                float4 v8481 = float4(asfloat(g_srv_t254.Load2(v8480)), 0.0f, 0.0f);
                float v8482 = v8481.x;
                float v8483 = v8481.y;
                uint v8484 = asuint(v8482);
                v8485 = asuint(v8483);
                v8486 = (v8484 & 2147483647u);
                bool v8487 = (v8486 == 0u);
                if (v8487) {
                    _pc = 8488u;
                } else {
                    _pc = 8492u;
                }
            }
            if (_pc == 8488u) {
                uint v8489 = (v8479 % 4095u);
                uint v8490 = (v8489 + 1u);
                uint v8491 = (v8490 << 2u);
                g_uav_u253.Store(v8491, v8479);
                _pc = 8492u;
            }
            if (_pc == 8492u) {
                uint v8493 = (v29 + v8486);
                v8494 = min(v8493, 2097151u);
                uint v8497 = (v8472 & 65535u);
                uint v8498 = (v8485 + v8497);
                float4 v8499 = asfloat(heap_rwbab(NonUniformResourceIndex(v8494)).Load4(v8498));
                float v8500 = v8499.x;
                v8501 = asuint(v8500);
                float v8502 = v8499.y;
                v8503 = asuint(v8502);
                float v8504 = v8499.z;
                v8505 = asuint(v8504);
                float v8506 = v8499.w;
                v8507 = asuint(v8506);
                v8508 = (v8471 ? v254 : v7873);
                v8509 = (v8471 ? v367 : v7874);
                v8510 = (v8471 ? v370 : v7875);
                v8511 = (v8471 ? v373 : v7876);
                v8512 = (v8471 ? v7859 : v7877);
                v8513 = (v8471 ? v7585 : v7859);
                v8515 = v8513;
                v8516 = v8512;
                v8517 = v8473;
                v8518 = v8509;
                v8519 = v8474;
                v8520 = v8510;
                v8521 = v8508;
                v8522 = v8501;
                v8523 = v8503;
                v8524 = v8505;
                v8525 = v8507;
                v8526 = v8511;
                _pc = 8514u;
            }
            if (_pc == 8514u) {
                bool v8527 = (v7606 < v7605);
                v8528 = (v8527 ? v7606 : v7605);
                bool v8529 = (v8528 < v7604);
                v8530 = (v8529 ? v8528 : v7604);
                bool v8531 = (4294967295u != v8530);
                if (v8531) {
                    _pc = 8533u;
                } else {
                    v8569 = v7855;
                    _pc = 8568u;
                }
            }
            if (_pc == 8533u) {
                bool v8534 = (v7606 > v7605);
                v8535 = (v8534 ? v7606 : v7605);
                bool v8536 = (v8535 < v7604);
                uint v8537 = (v8536 ? v8535 : v7604);
                bool v8538 = (v8528 > v8537);
                v8539 = (v8538 ? v8528 : v8537);
                bool v8540 = (4294967295u != v8539);
                if (v8540) {
                    _pc = 8542u;
                } else {
                    v8562 = v7855;
                    _pc = 8561u;
                }
            }
            if (_pc == 8542u) {
                bool v8543 = (v8535 > v7604);
                uint v8544 = (v8543 ? v8535 : v7604);
                bool v8545 = (4294967295u != v8544);
                uint v8546 = (128u + v7855);
                v8547 = (v8545 ? v8546 : v7855);
                uint v8548 = (v8544 & 536870911u);
                v8549 = (v8545 ? v8548 : v8544);
                uint v8550 = (2044u & v8547);
                v8551 = (v8545 ? v8550 : v7605);
                if (v8545) {
                    _pc = 8552u;
                } else {
                    _pc = 8555u;
                }
            }
            if (_pc == 8552u) {
                uint v8553 = (v8551 >> 2u);
                uint v8554 = v8553;
                lds[v8554] = v8549;
                _pc = 8555u;
            }
            if (_pc == 8555u) {
                v8556 = (128u + v8547);
                uint v8557 = (v8539 & 536870911u);
                uint v8558 = (2044u & v8556);
                uint v8559 = (v8558 >> 2u);
                uint v8560 = v8559;
                lds[v8560] = v8557;
                v8562 = v8556;
                _pc = 8561u;
            }
            if (_pc == 8561u) {
                v8563 = (128u + v8562);
                uint v8564 = (v8530 & 536870911u);
                uint v8565 = (2044u & v8563);
                uint v8566 = (v8565 >> 2u);
                uint v8567 = v8566;
                lds[v8567] = v8564;
                v8569 = v8563;
                _pc = 8568u;
            }
            if (_pc == 8568u) {
                bool v8570 = (6u == v7891);
                if (v8570) {
                    _pc = 8572u;
                } else {
                    v8958 = v8569;
                    v8959 = v8517;
                    v8960 = v8518;
                    v8961 = v8519;
                    v8962 = v8520;
                    v8963 = v7593;
                    v8964 = v8521;
                    v8965 = v8526;
                    v8966 = v7856;
                    v8967 = v7869;
                    v8968 = v7858;
                    v8969 = v7859;
                    v8970 = v8452;
                    _pc = 8957u;
                }
            }
            if (_pc == 8572u) {
                v8573 = (16777215u < v8522);
                v8574 = (7u != v8452);
                bool v8575 = (v8574 != true);
                bool v8576 = (v8573 ? v8575 : true);
                if (v8576) {
                    v8944 = v8569;
                    v8945 = v8517;
                    v8946 = v8518;
                    v8947 = v8519;
                    v8948 = v8520;
                    v8949 = v7593;
                    v8950 = v8521;
                    v8951 = v8526;
                    v8952 = v7856;
                    v8953 = v7869;
                    v8954 = 8u;
                    v8955 = v7858;
                    v8956 = 4294967295u;
                    _pc = 8943u;
                } else {
                    _pc = 8577u;
                }
            }
            if (_pc == 8577u) {
                uint v8578 = (v7859 >> 3u);
                uint64_t v8579 = uint64_t(v8578);
                uint64_t v8580 = (v8579 << 6ull);
                uint v8581 = uint(v8580);
                uint64_t v8582 = (v8580 >> 32ull);
                uint v8583 = uint(v8582);
                v8584 = (v8581 + v7532);
                bool v8585 = (v8584 < v8581);
                v8586 = (1073741823u & v8524);
                bool v8587 = (v8574 && v8585);
                bool v8588 = (v8573 && v8587);
                uint v8589 = (v7533 + v8583);
                uint v8590 = (v8588 ? 1u : 0u);
                v8591 = (v8589 + v8590);
                uint v8592 = (v8569 << 13u);
                v8593 = (1073741823u != v8586);
                uint v8594 = (v8592 & 4293918720u);
                v8595 = (v8594 | v8569);
                v8596 = (v8584 + 64u);
                bool v8597 = (v8596 < v8584);
                uint v8598 = (v8597 ? 1u : 0u);
                uint v8599 = (v8591 + v8598);
                uint v8600 = (v8596 >> 16u);
                uint v8601 = (v8599 & 255u);
                uint v8602 = (v8601 << 16u);
                uint v8603 = (v8600 | v8602);
                v8604 = min(v8603, 2097151u);
                uint v8605 = (v8604 << 3u);
                float4 v8606 = float4(asfloat(g_srv_t254.Load2(v8605)), 0.0f, 0.0f);
                float v8607 = v8606.x;
                float v8608 = v8606.y;
                uint v8609 = asuint(v8607);
                v8610 = asuint(v8608);
                v8611 = (v8609 & 2147483647u);
                bool v8612 = (v8611 == 0u);
                if (v8612) {
                    _pc = 8613u;
                } else {
                    _pc = 8617u;
                }
            }
            if (_pc == 8613u) {
                uint v8614 = (v8604 % 4095u);
                uint v8615 = (v8614 + 1u);
                uint v8616 = (v8615 << 2u);
                g_uav_u253.Store(v8616, v8604);
                _pc = 8617u;
            }
            if (_pc == 8617u) {
                uint v8618 = (v29 + v8611);
                v8619 = min(v8618, 2097151u);
                uint v8622 = (v8596 & 65535u);
                uint v8623 = (v8610 + v8622);
                float4 v8624 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8619)).Load3(v8623)), 0.0f);
                v8625 = v8624.x;
                v8626 = v8624.y;
                v8627 = v8624.z;
                bool v8628 = (v8574 && v8593);
                bool v8629 = (v8573 && v8628);
                v8630 = (v8629 ? v8586 : 4294967295u);
                bool v8631 = (int(4294967295u) < int(v8524));
                if (v8631) {
                    _pc = 8633u;
                } else {
                    v8916 = v8517;
                    v8917 = v8518;
                    v8918 = v8519;
                    v8919 = v8520;
                    v8920 = v8521;
                    v8921 = v8526;
                    _pc = 8915u;
                }
            }
            if (_pc == 8633u) {
                v8634 = (v8584 + 76u);
                bool v8635 = (v8634 < v8584);
                uint v8636 = (v8635 ? 1u : 0u);
                uint v8637 = (v8591 + v8636);
                uint v8638 = (v8634 >> 16u);
                uint v8639 = (v8637 & 255u);
                uint v8640 = (v8639 << 16u);
                uint v8641 = (v8638 | v8640);
                v8642 = min(v8641, 2097151u);
                uint v8643 = (v8642 << 3u);
                float4 v8644 = float4(asfloat(g_srv_t254.Load2(v8643)), 0.0f, 0.0f);
                float v8645 = v8644.x;
                float v8646 = v8644.y;
                uint v8647 = asuint(v8645);
                v8648 = asuint(v8646);
                v8649 = (v8647 & 2147483647u);
                bool v8650 = (v8649 == 0u);
                if (v8650) {
                    _pc = 8651u;
                } else {
                    _pc = 8655u;
                }
            }
            if (_pc == 8651u) {
                uint v8652 = (v8642 % 4095u);
                uint v8653 = (v8652 + 1u);
                uint v8654 = (v8653 << 2u);
                g_uav_u253.Store(v8654, v8642);
                _pc = 8655u;
            }
            if (_pc == 8655u) {
                uint v8656 = (v29 + v8649);
                v8657 = min(v8656, 2097151u);
                uint v8660 = (v8634 & 65535u);
                uint v8661 = (v8648 + v8660);
                float4 v8662 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8657)).Load(v8661)), 0.0f, 0.0f, 0.0f);
                v8663 = v8662.x;
                v8664 = (v8584 + 80u);
                bool v8665 = (v8664 < v8584);
                uint v8666 = (v8665 ? 1u : 0u);
                uint v8667 = (v8591 + v8666);
                uint v8668 = (v8664 >> 16u);
                uint v8669 = (v8667 & 255u);
                uint v8670 = (v8669 << 16u);
                uint v8671 = (v8668 | v8670);
                v8672 = min(v8671, 2097151u);
                uint v8673 = (v8672 << 3u);
                float4 v8674 = float4(asfloat(g_srv_t254.Load2(v8673)), 0.0f, 0.0f);
                float v8675 = v8674.x;
                float v8676 = v8674.y;
                uint v8677 = asuint(v8675);
                v8678 = asuint(v8676);
                v8679 = (v8677 & 2147483647u);
                bool v8680 = (v8679 == 0u);
                if (v8680) {
                    _pc = 8681u;
                } else {
                    _pc = 8685u;
                }
            }
            if (_pc == 8681u) {
                uint v8682 = (v8672 % 4095u);
                uint v8683 = (v8682 + 1u);
                uint v8684 = (v8683 << 2u);
                g_uav_u253.Store(v8684, v8672);
                _pc = 8685u;
            }
            if (_pc == 8685u) {
                uint v8686 = (v29 + v8679);
                v8687 = min(v8686, 2097151u);
                uint v8690 = (v8664 & 65535u);
                uint v8691 = (v8678 + v8690);
                float4 v8692 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8687)).Load(v8691)), 0.0f, 0.0f, 0.0f);
                v8693 = v8692.x;
                v8694 = (v8584 + 84u);
                bool v8695 = (v8694 < v8584);
                uint v8696 = (v8695 ? 1u : 0u);
                uint v8697 = (v8591 + v8696);
                uint v8698 = (v8694 >> 16u);
                uint v8699 = (v8697 & 255u);
                uint v8700 = (v8699 << 16u);
                uint v8701 = (v8698 | v8700);
                v8702 = min(v8701, 2097151u);
                uint v8703 = (v8702 << 3u);
                float4 v8704 = float4(asfloat(g_srv_t254.Load2(v8703)), 0.0f, 0.0f);
                float v8705 = v8704.x;
                float v8706 = v8704.y;
                uint v8707 = asuint(v8705);
                v8708 = asuint(v8706);
                v8709 = (v8707 & 2147483647u);
                bool v8710 = (v8709 == 0u);
                if (v8710) {
                    _pc = 8711u;
                } else {
                    _pc = 8715u;
                }
            }
            if (_pc == 8711u) {
                uint v8712 = (v8702 % 4095u);
                uint v8713 = (v8712 + 1u);
                uint v8714 = (v8713 << 2u);
                g_uav_u253.Store(v8714, v8702);
                _pc = 8715u;
            }
            if (_pc == 8715u) {
                uint v8716 = (v29 + v8709);
                v8717 = min(v8716, 2097151u);
                uint v8720 = (v8694 & 65535u);
                uint v8721 = (v8708 + v8720);
                float4 v8722 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8717)).Load(v8721)), 0.0f, 0.0f, 0.0f);
                v8723 = v8722.x;
                v8724 = (v8584 + 88u);
                bool v8725 = (v8724 < v8584);
                uint v8726 = (v8725 ? 1u : 0u);
                uint v8727 = (v8591 + v8726);
                uint v8728 = (v8724 >> 16u);
                uint v8729 = (v8727 & 255u);
                uint v8730 = (v8729 << 16u);
                uint v8731 = (v8728 | v8730);
                v8732 = min(v8731, 2097151u);
                uint v8733 = (v8732 << 3u);
                float4 v8734 = float4(asfloat(g_srv_t254.Load2(v8733)), 0.0f, 0.0f);
                float v8735 = v8734.x;
                float v8736 = v8734.y;
                uint v8737 = asuint(v8735);
                v8738 = asuint(v8736);
                v8739 = (v8737 & 2147483647u);
                bool v8740 = (v8739 == 0u);
                if (v8740) {
                    _pc = 8741u;
                } else {
                    _pc = 8745u;
                }
            }
            if (_pc == 8741u) {
                uint v8742 = (v8732 % 4095u);
                uint v8743 = (v8742 + 1u);
                uint v8744 = (v8743 << 2u);
                g_uav_u253.Store(v8744, v8732);
                _pc = 8745u;
            }
            if (_pc == 8745u) {
                uint v8746 = (v29 + v8739);
                v8747 = min(v8746, 2097151u);
                uint v8750 = (v8724 & 65535u);
                uint v8751 = (v8738 + v8750);
                float4 v8752 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8747)).Load(v8751)), 0.0f, 0.0f, 0.0f);
                v8753 = v8752.x;
                v8754 = (v8584 + 92u);
                bool v8755 = (v8754 < v8584);
                uint v8756 = (v8755 ? 1u : 0u);
                uint v8757 = (v8591 + v8756);
                uint v8758 = (v8754 >> 16u);
                uint v8759 = (v8757 & 255u);
                uint v8760 = (v8759 << 16u);
                uint v8761 = (v8758 | v8760);
                v8762 = min(v8761, 2097151u);
                uint v8763 = (v8762 << 3u);
                float4 v8764 = float4(asfloat(g_srv_t254.Load2(v8763)), 0.0f, 0.0f);
                float v8765 = v8764.x;
                float v8766 = v8764.y;
                uint v8767 = asuint(v8765);
                v8768 = asuint(v8766);
                v8769 = (v8767 & 2147483647u);
                bool v8770 = (v8769 == 0u);
                if (v8770) {
                    _pc = 8771u;
                } else {
                    _pc = 8775u;
                }
            }
            if (_pc == 8771u) {
                uint v8772 = (v8762 % 4095u);
                uint v8773 = (v8772 + 1u);
                uint v8774 = (v8773 << 2u);
                g_uav_u253.Store(v8774, v8762);
                _pc = 8775u;
            }
            if (_pc == 8775u) {
                uint v8776 = (v29 + v8769);
                v8777 = min(v8776, 2097151u);
                uint v8780 = (v8754 & 65535u);
                uint v8781 = (v8768 + v8780);
                float4 v8782 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8777)).Load2(v8781)), 0.0f, 0.0f);
                v8783 = v8782.x;
                v8784 = v8782.y;
                v8785 = (v8584 + 100u);
                bool v8786 = (v8785 < v8584);
                uint v8787 = (v8786 ? 1u : 0u);
                uint v8788 = (v8591 + v8787);
                uint v8789 = (v8785 >> 16u);
                uint v8790 = (v8788 & 255u);
                uint v8791 = (v8790 << 16u);
                uint v8792 = (v8789 | v8791);
                v8793 = min(v8792, 2097151u);
                uint v8794 = (v8793 << 3u);
                float4 v8795 = float4(asfloat(g_srv_t254.Load2(v8794)), 0.0f, 0.0f);
                float v8796 = v8795.x;
                float v8797 = v8795.y;
                uint v8798 = asuint(v8796);
                v8799 = asuint(v8797);
                v8800 = (v8798 & 2147483647u);
                bool v8801 = (v8800 == 0u);
                if (v8801) {
                    _pc = 8802u;
                } else {
                    _pc = 8806u;
                }
            }
            if (_pc == 8802u) {
                uint v8803 = (v8793 % 4095u);
                uint v8804 = (v8803 + 1u);
                uint v8805 = (v8804 << 2u);
                g_uav_u253.Store(v8805, v8793);
                _pc = 8806u;
            }
            if (_pc == 8806u) {
                uint v8807 = (v29 + v8800);
                v8808 = min(v8807, 2097151u);
                uint v8811 = (v8785 & 65535u);
                uint v8812 = (v8799 + v8811);
                float4 v8813 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8808)).Load(v8812)), 0.0f, 0.0f, 0.0f);
                v8814 = v8813.x;
                v8815 = (v8584 + 104u);
                bool v8816 = (v8815 < v8584);
                uint v8817 = (v8816 ? 1u : 0u);
                uint v8818 = (v8591 + v8817);
                uint v8819 = (v8815 >> 16u);
                uint v8820 = (v8818 & 255u);
                uint v8821 = (v8820 << 16u);
                uint v8822 = (v8819 | v8821);
                v8823 = min(v8822, 2097151u);
                uint v8824 = (v8823 << 3u);
                float4 v8825 = float4(asfloat(g_srv_t254.Load2(v8824)), 0.0f, 0.0f);
                float v8826 = v8825.x;
                float v8827 = v8825.y;
                uint v8828 = asuint(v8826);
                v8829 = asuint(v8827);
                v8830 = (v8828 & 2147483647u);
                bool v8831 = (v8830 == 0u);
                if (v8831) {
                    _pc = 8832u;
                } else {
                    _pc = 8836u;
                }
            }
            if (_pc == 8832u) {
                uint v8833 = (v8823 % 4095u);
                uint v8834 = (v8833 + 1u);
                uint v8835 = (v8834 << 2u);
                g_uav_u253.Store(v8835, v8823);
                _pc = 8836u;
            }
            if (_pc == 8836u) {
                uint v8837 = (v29 + v8830);
                v8838 = min(v8837, 2097151u);
                uint v8841 = (v8815 & 65535u);
                uint v8842 = (v8829 + v8841);
                float4 v8843 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8838)).Load(v8842)), 0.0f, 0.0f, 0.0f);
                v8844 = v8843.x;
                v8845 = (v8584 + 108u);
                bool v8846 = (v8845 < v8584);
                uint v8847 = (v8846 ? 1u : 0u);
                uint v8848 = (v8591 + v8847);
                uint v8849 = (v8845 >> 16u);
                uint v8850 = (v8848 & 255u);
                uint v8851 = (v8850 << 16u);
                uint v8852 = (v8849 | v8851);
                v8853 = min(v8852, 2097151u);
                uint v8854 = (v8853 << 3u);
                float4 v8855 = float4(asfloat(g_srv_t254.Load2(v8854)), 0.0f, 0.0f);
                float v8856 = v8855.x;
                float v8857 = v8855.y;
                uint v8858 = asuint(v8856);
                v8859 = asuint(v8857);
                v8860 = (v8858 & 2147483647u);
                bool v8861 = (v8860 == 0u);
                if (v8861) {
                    _pc = 8862u;
                } else {
                    _pc = 8866u;
                }
            }
            if (_pc == 8862u) {
                uint v8863 = (v8853 % 4095u);
                uint v8864 = (v8863 + 1u);
                uint v8865 = (v8864 << 2u);
                g_uav_u253.Store(v8865, v8853);
                _pc = 8866u;
            }
            if (_pc == 8866u) {
                uint v8867 = (v29 + v8860);
                v8868 = min(v8867, 2097151u);
                uint v8871 = (v8845 & 65535u);
                uint v8872 = (v8859 + v8871);
                float4 v8873 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v8868)).Load(v8872)), 0.0f, 0.0f, 0.0f);
                float v8874 = v8873.x;
                float v8875 = (v8663 * v366);
                float v8879 = (v8663 * v233);
                float v8883 = (v8753 * v366);
                float v8887 = (v8753 * v233);
                float v8890 = (v8814 * v366);
                float v8894 = (v8814 * v233);
                float v8897 = mad(v8693, v369, v8875);
                float v8898 = mad(v8783, v369, v8883);
                float v8899 = mad(v8693, v245, v8879);
                float v8900 = mad(v8783, v245, v8887);
                float v8901 = mad(v8844, v369, v8890);
                float v8902 = mad(v8844, v245, v8894);
                float v8903 = mad(v8723, v372, v8897);
                v8904 = asuint(v8903);
                float v8905 = mad(v8784, v372, v8898);
                v8906 = asuint(v8905);
                float v8907 = mad(v8723, v253, v8899);
                v8908 = asuint(v8907);
                float v8909 = mad(v8874, v372, v8901);
                v8910 = asuint(v8909);
                float v8911 = mad(v8784, v253, v8900);
                v8912 = asuint(v8911);
                float v8913 = mad(v8874, v253, v8902);
                v8914 = asuint(v8913);
                v8916 = v8908;
                v8917 = v8904;
                v8918 = v8912;
                v8919 = v8906;
                v8920 = v8914;
                v8921 = v8910;
                _pc = 8915u;
            }
            if (_pc == 8915u) {
                float v8922 = asfloat(v8917);
                float v8923 = (v8922 + v8625);
                v8924 = asuint(v8923);
                float v8925 = asfloat(v8919);
                float v8926 = (v8925 + v8626);
                v8927 = asuint(v8926);
                float v8928 = asfloat(v8921);
                float v8929 = (v8928 + v8627);
                v8930 = asuint(v8929);
                uint v8931 = (v8523 >> 24u);
                uint v8932 = (2u & v8931);
                uint v8933 = (4294967293u & v7593);
                uint v8934 = (v8932 | v8933);
                uint v8935 = (4294967235u & v8934);
                uint v8936 = (32u | v8935);
                uint v8937 = (v8523 << 7u);
                uint v8938 = (2147483520u & v8937);
                uint v8939 = (4294967168u & v8938);
                uint v8940 = (127u & v8936);
                v8941 = (v8939 | v8940);
                v8944 = v8595;
                v8945 = v8916;
                v8946 = v8924;
                v8947 = v8918;
                v8948 = v8927;
                v8949 = v8941;
                v8950 = v8920;
                v8951 = v8930;
                v8952 = v8630;
                v8953 = v8525;
                v8954 = v8452;
                v8955 = 0u;
                v8956 = v8630;
                _pc = 8943u;
            }
            if (_pc == 8943u) {
                v8958 = v8944;
                v8959 = v8945;
                v8960 = v8946;
                v8961 = v8947;
                v8962 = v8948;
                v8963 = v8949;
                v8964 = v8950;
                v8965 = v8951;
                v8966 = v8952;
                v8967 = v8953;
                v8968 = v8955;
                v8969 = v8956;
                v8970 = v8954;
                _pc = 8957u;
            }
            if (_pc == 8957u) {
                bool v8971 = (4u > v8970);
                if (v8971) {
                    _pc = 8973u;
                } else {
                    v9041 = v7583;
                    v9042 = v7584;
                    v9043 = v7587;
                    v9044 = v8969;
                    _pc = 9040u;
                }
            }
            if (_pc == 8973u) {
                bool v8974 = (0u == v8970);
                float v8975 = asfloat(v8449);
                v8976 = (1.0f / v8975);
                v8977 = asuint(v8976);
                uint v8978 = (v8522 >> 7u);
                uint v8979 = uint(int(v8963) >> int(2u));
                uint v8980 = (v8979 & 3u);
                uint v8981 = (v8980 << 30u);
                uint v8982 = uint(int(v8981) >> int(30u));
                uint v8983 = (v8974 ? 1u : 0u);
                uint v8984 = uint(int(v8449) >> int(16u));
                uint v8985 = (v8984 << 8u);
                uint v8986 = uint(int(v8985) >> int(8u));
                uint v8987 = (v8982 << 8u);
                uint v8988 = uint(int(v8987) >> int(8u));
                uint v8989 = (v8986 * v8988);
                uint v8990 = (v8983 & v8978);
                float v8991 = asfloat(v8448);
                v8992 = (v8976 * v8991);
                v8997 = asuint(v8992);
                bool v8998 = (int(0u) > int(v8989));
                bool v8999 = (0u != v8990);
                bool v9000 = (0.0f > v8992);
                uint v9001 = (v8999 ? 1u : 4294967295u);
                bool v9002 = (v8992 >= v7898);
                v9003 = (v9001 | v8969);
                bool v9004 = (v9000 || v9002);
                bool v9005 = (v8998 || v9004);
                if (v9005) {
                    v9041 = v7583;
                    v9042 = v7584;
                    v9043 = v7587;
                    v9044 = v9003;
                    _pc = 9040u;
                } else {
                    _pc = 9006u;
                }
            }
            if (_pc == 9006u) {
                uint v9007 = (v8963 >> 4u);
                uint v9008 = (v9007 & 3u);
                uint v9009 = (v8522 & 1u);
                uint v9010 = (v9009 | v9008);
                bool v9011 = (1u != v9010);
                uint v9012 = (v9011 ? 254u : v8515);
                bool v9013 = (0.0f < v8976);
                uint v9014 = (v8963 >> 1u);
                uint v9015 = (v9014 & 1u);
                uint v9016 = (v9011 ? v9015 : v9010);
                bool v9017 = (v9011 && v9013);
                uint v9018 = (v9017 ? v9012 : 255u);
                uint v9019 = (v9011 ? v9018 : v8977);
                float v9020 = asfloat(v7584);
                float v9021 = min(v9020, v8992);
                uint v9027 = asuint(v9021);
                uint v9028 = (v9011 ? v9027 : v8515);
                uint v9029 = (v9016 ^ v9019);
                uint v9030 = (v9011 ? v9029 : v8977);
                bool v9031 = (254u == v9030);
                bool v9032 = (v9011 && v9031);
                uint v9033 = (v9032 ? v9028 : v7584);
                v9034 = (v9011 ? v9033 : v7584);
                uint v9035 = (v9032 ? v7587 : v8515);
                v9036 = (v9011 ? v9035 : v8515);
                uint v9037 = (v9032 ? v7583 : v8997);
                v9038 = (v9011 ? v9037 : v8997);
                v9041 = v9038;
                v9042 = v9034;
                v9043 = v9036;
                v9044 = v9003;
                _pc = 9040u;
            }
            if (_pc == 9040u) {
                uint v9045 = (14u & v8970);
                bool v9046 = (4u == v9045);
                if (v9046) {
                    _pc = 9048u;
                } else {
                    v9124 = v8966;
                    v9125 = v9044;
                    v9126 = 4294967295u;
                    v9127 = 4294967295u;
                    v9128 = 4294967295u;
                    v9129 = v8448;
                    v9130 = v8450;
                    _pc = 9123u;
                }
            }
            if (_pc == 9048u) {
                uint v9049 = (v8449 & 4u);
                uint v9050 = (v9049 | 1u);
                uint v9051 = (v8450 & 4u);
                uint v9052 = (v9051 | 2u);
                uint v9053 = (v8451 << 29u);
                uint v9054 = (v8448 << 29u);
                uint v9055 = (v9050 << 29u);
                uint v9056 = (v9055 | v8449);
                uint v9057 = (v9052 << 29u);
                uint v9058 = (v9057 | v8450);
                uint v9059 = (v8451 | v9053);
                uint v9060 = (v9059 | 1610612736u);
                uint v9061 = (v9054 & 2147483648u);
                uint v9062 = (v9061 | v8448);
                bool v9063 = (v9056 < v9058);
                uint v9064 = (v9063 ? v9056 : v9058);
                bool v9065 = (v9064 < v9060);
                uint v9066 = (v9065 ? v9064 : v9060);
                bool v9067 = (v9056 > v9058);
                uint v9068 = (v9067 ? v9056 : v9058);
                bool v9069 = (v9068 < v9060);
                uint v9070 = (v9069 ? v9068 : v9060);
                bool v9071 = (v9064 > v9070);
                v9072 = (v9071 ? v9064 : v9070);
                bool v9073 = (v9068 > v9060);
                v9074 = (v9073 ? v9068 : v9060);
                bool v9075 = (v9062 < v9066);
                v9076 = (v9075 ? v9062 : v9066);
                bool v9077 = (v9062 > v9066);
                v9078 = (v9077 ? v9062 : v9066);
                bool v9079 = (v8966 != v9044);
                if (v9079) {
                    _pc = 9081u;
                } else {
                    v9113 = v9076;
                    v9114 = v9074;
                    v9115 = v9072;
                    v9116 = v9078;
                    v9117 = v8450;
                    _pc = 9112u;
                }
            }
            if (_pc == 9081u) {
                bool v9082 = (v9078 < v9072);
                uint v9083 = (v9082 ? v9078 : v9072);
                bool v9084 = (v9078 > v9072);
                uint v9085 = (v9084 ? v9078 : v9072);
                bool v9086 = (v9085 < v9074);
                uint v9087 = (v9086 ? v9085 : v9074);
                bool v9088 = (v9083 > v9087);
                uint v9089 = (v9088 ? v9083 : v9087);
                bool v9090 = (v9083 < v9074);
                uint v9091 = (v9090 ? v9083 : v9074);
                bool v9092 = (v9085 > v9074);
                uint v9093 = (v9092 ? v9085 : v9074);
                uint v9094 = (v9076 & 536870911u);
                uint v9095 = (v9094 << 3u);
                uint v9096 = uint(int(v9095) >> int(3u));
                uint v9097 = (v9089 & 536870911u);
                uint v9098 = (v9097 << 3u);
                uint v9099 = uint(int(v9098) >> int(3u));
                uint v9100 = (v9091 & 536870911u);
                uint v9101 = (v9100 << 3u);
                v9102 = uint(int(v9101) >> int(3u));
                bool v9103 = (v9099 == v8966);
                bool v9104 = (v9102 == v8966);
                uint v9105 = (v9103 ? v9093 : 4294967295u);
                bool v9106 = (v9096 == v8966);
                uint v9107 = (v9104 ? v9089 : v9105);
                v9108 = (v9106 ? v9089 : 4294967295u);
                bool v9109 = (v9104 || v9106);
                v9110 = (v9109 ? v9093 : 4294967295u);
                v9111 = (v9106 ? v9091 : v9107);
                v9113 = v9111;
                v9114 = 4294967295u;
                v9115 = v9108;
                v9116 = v9110;
                v9117 = v9102;
                _pc = 9112u;
            }
            if (_pc == 9112u) {
                uint v9118 = (v9113 & 536870911u);
                uint v9119 = (v9118 << 3u);
                v9120 = uint(int(v9119) >> int(3u));
                bool v9121 = (int(4294967295u) > int(v9113));
                v9122 = (v9121 ? v9120 : v9044);
                v9124 = v9122;
                v9125 = v9120;
                v9126 = v9114;
                v9127 = v9115;
                v9128 = v9116;
                v9129 = v9120;
                v9130 = v9117;
                _pc = 9123u;
            }
            if (_pc == 9123u) {
                v9132 = v9041;
                v9133 = v9042;
                v9134 = v8515;
                v9135 = v8516;
                v9136 = v9043;
                v9137 = v8958;
                v9138 = v8959;
                v9139 = v8960;
                v9140 = v8961;
                v9141 = v8962;
                v9142 = v8963;
                v9143 = v8964;
                v9144 = v8522;
                v9145 = v8523;
                v9146 = v8524;
                v9147 = v8525;
                v9148 = v8965;
                v9149 = v9124;
                v9150 = v8967;
                v9151 = 3u;
                v9152 = v8968;
                v9153 = v9125;
                v9154 = v9126;
                v9155 = v9127;
                v9156 = v9128;
                v9157 = v9129;
                v9158 = v9130;
                _pc = 9131u;
            }
            if (_pc == 9131u) {
                bool v9159 = (3u != v9151);
                if (v9159) {
                    _pc = 9163u; break;
                } else {
                    _pc = 9160u;
                }
            }
            if (_pc == 9160u) {
                v9161 = (v7581 + 1u);
                bool v9162 = (v9161 < 4096u);
                if (v9162) {
                    v7581 = v9161;
                    v7582 = v7861;
                    v7583 = v9132;
                    v7584 = v9133;
                    v7585 = v9134;
                    v7586 = v9135;
                    v7587 = v9136;
                    v7588 = v9137;
                    v7589 = v9138;
                    v7590 = v9139;
                    v7591 = v9140;
                    v7592 = v9141;
                    v7593 = v9142;
                    v7594 = v9143;
                    v7595 = v9144;
                    v7596 = v9145;
                    v7597 = v9146;
                    v7598 = v9147;
                    v7599 = v9148;
                    v7600 = v9149;
                    v7601 = v9150;
                    v7602 = v9152;
                    v7603 = v9153;
                    v7604 = v9154;
                    v7605 = v9155;
                    v7606 = v9156;
                    v7607 = v9157;
                    v7608 = v9158;
                    _pc = 7580u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
    if (_pc == 9163u) {
        v9164 = (0u != v9136);
        v9165 = (4294967295u == v7867);
        bool v9166 = (v9165 != true);
        bool v9167 = (v9164 ? false : v9166);
        bool v9168 = (v7523 ? v9167 : true);
        bool v9169 = (v7522 ? v9167 : v9168);
        if (v9169) {
            v9204 = 0u;
            v9205 = 0u;
            _pc = 9203u;
        } else {
            _pc = 9170u;
        }
    }
    if (_pc == 9170u) {
        float v9175 = asfloat(v9132);
        float v9176 = asfloat(v9133);
        bool v9177 = (v9175 < v9176);
        bool v9183 = (v9179 < v9175);
        bool v9184 = (v9180 > v9176);
        bool v9185 = (v9175 >= v9182);
        bool v9186 = (v9165 && v9185);
        bool v9187 = (v9164 ? v9185 : v9186);
        bool v9188 = (v7523 && v9187);
        bool v9189 = (v7522 ? v9187 : v9188);
        bool v9190 = (v225 && v9189);
        v9191 = (v9190 ? 1u : 0u);
        bool v9192 = (v9183 && v9184);
        bool v9193 = (v9184 || v9185);
        bool v9194 = (v9183 ? v9193 : v9185);
        bool v9195 = (v9177 ? v9194 : v9192);
        bool v9196 = (v9165 && v9195);
        bool v9197 = (v9164 ? v9195 : v9196);
        bool v9198 = (v7523 && v9197);
        bool v9199 = (v7522 ? v9197 : v9198);
        bool v9200 = (v225 && v9199);
        v9201 = (v9200 ? 4294967295u : 0u);
        v9204 = v9191;
        v9205 = v9201;
        _pc = 9203u;
    }
    if (_pc == 9203u) {
        bool v9206 = (4294967295u == v9205);
        bool v9207 = (0u != v9204);
        bool v9208 = (v7523 && v9206);
        bool v9209 = (v7522 ? v9206 : v9208);
        bool v9210 = (v225 && v9209);
        v9211 = (v9210 ? 1u : 0u);
        bool v9212 = (v9206 && v9207);
        bool v9213 = (v7523 && v9212);
        bool v9214 = (v7522 ? v9212 : v9213);
        bool v9215 = (v225 && v9214);
        v9216 = (v9215 ? 1u : 0u);
        v9219 = v9211;
        v9220 = v9216;
        v9221 = v9144;
        v9222 = v9146;
        v9223 = v9147;
        v9224 = v9148;
        v9225 = v9149;
        v9226 = v9158;
        _pc = 9218u;
    }
    if (_pc == 9218u) {
        v9229 = v7529;
        v9230 = v9219;
        v9231 = v9220;
        v9232 = v9221;
        v9233 = v9222;
        v9234 = v9223;
        v9235 = v9224;
        v9236 = v9225;
        v9237 = v9226;
        _pc = 9228u;
    }
    if (_pc == 9228u) {
        bool v9238 = (v7522 || v7523);
        if (v9238) {
            v10921 = v9229;
            v10922 = v9230;
            _pc = 10920u;
        } else {
            _pc = 9239u;
        }
    }
    if (_pc == 9239u) {
        uint v9240 = (16383u & v9232);
        uint v9241 = (v7505 | v9229);
        uint v9242 = (v9240 * 116u);
        float4 v9246 = float4(asfloat(heap_bab(v9243).Load(v9242)), 0.0f, 0.0f, 0.0f);
        float v9247 = v9246.x;
        uint v9248 = asuint(v9247);
        bool v9249 = (4290772992u > v9248);
        v9250 = (v9249 ? v9240 : 65535u);
        bool v9251 = (0u == v9241);
        if (v9251) {
            _pc = 9253u;
        } else {
            v10921 = v9250;
            v10922 = 0u;
            _pc = 10920u;
        }
    }
    if (_pc == 9253u) {
        bool v9270 = (v9269 == 0u);
        if (v9270) {
            _pc = 9271u;
        } else {
            _pc = 9275u;
        }
    }
    if (_pc == 9271u) {
        uint v9272 = (v9262 % 4095u);
        uint v9273 = (v9272 + 1u);
        uint v9274 = (v9273 << 2u);
        g_uav_u253.Store(v9274, v9262);
        _pc = 9275u;
    }
    if (_pc == 9275u) {
        float4 v9282 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9277)).Load(v9281)), 0.0f, 0.0f, 0.0f);
        float v9283 = v9282.x;
        v9284 = asuint(v9283);
        uint v9285 = WaveGetLaneIndex();
        uint v9286 = (v9285 & 31u);
        uint v9287 = (v9286 & 31u);
        uint v9288 = (1u << v9287);
        uint v9289 = (v9288 - 1u);
        bool v9290 = (v9286 >= 32u);
        uint v9291 = (v9290 ? 4294967295u : v9289);
        uint v9292 = countbits(v9291);
        v9299 = (v9292 << 2u);
        uint v9300 = (v9299 >> 2u);
        uint v9301 = v9300;
        lds[v9301] = 4294967295u;
        v9303 = 0u;
        v9304 = 0u;
        v9305 = 1176256512u;
        v9306 = 1176256512u;
        v9307 = 0u;
        v9308 = 0u;
        v9309 = 0u;
        v9310 = v9299;
        v9311 = v238;
        v9312 = v367;
        v9313 = v249;
        v9314 = v370;
        v9315 = 0u;
        v9316 = v254;
        v9317 = v9233;
        v9318 = v9234;
        v9319 = v9235;
        v9320 = v9236;
        v9321 = v373;
        v9322 = v9284;
        v9323 = v9298;
        v9324 = 0u;
        v9325 = v9284;
        v9326 = 4294967295u;
        v9327 = 4294967295u;
        v9328 = 4294967295u;
        v9329 = v9237;
        _pc = 9302u;
    }
    if (_pc == 9302u) {
        while (true) {
            bool v9330 = (int(1u) > int(v9325));
            if (v9330) {
                _pc = 9332u;
            } else {
                v9576 = v9310;
                v9577 = v9322;
                v9578 = 3u;
                v9579 = v9324;
                v9580 = v9325;
                v9581 = v9329;
                _pc = 9575u;
            }
            if (_pc == 9332u) {
                uint v9333 = (2044u & v9310);
                uint v9334 = (v9310 >> 7u);
                uint v9335 = (v9334 & 4095u);
                uint v9336 = (v9333 >> 2u);
                uint v9337 = v9336;
                InterlockedExchange(lds[v9337], 4294967295u, v9338);
                bool v9339 = (int(0u) < int(v9338));
                uint v9340 = (v9310 >> 20u);
                uint v9341 = (v9339 ? v9340 : v9333);
                uint v9342 = (4294967168u + v9310);
                uint v9343 = (v9339 ? v9342 : v9310);
                uint v9344 = uint(int(v9338) >> int(2u));
                uint v9345 = (v9344 & 1u);
                uint v9346 = (v9345 << 31u);
                uint v9347 = uint(int(v9346) >> int(31u));
                v9348 = (v9339 ? v9347 : v9329);
                bool v9349 = (v9335 == v9341);
                uint v9350 = (v9343 & 524287u);
                v9351 = (v9339 ? v9350 : v9335);
                uint v9352 = (v9348 ^ 4294967295u);
                uint v9353 = (v9348 & v9338);
                uint v9354 = (v9352 & v9322);
                uint v9355 = (v9353 | v9354);
                v9356 = (v9339 ? v9355 : v9322);
                bool v9357 = (v9339 && v9349);
                uint v9358 = (v9357 ? 4u : 3u);
                v9359 = (v9339 ? v9358 : v9333);
                uint v9360 = (v9357 ? v9351 : v9343);
                v9361 = (v9339 ? v9360 : v9310);
                if (v9339) {
                    v9576 = v9361;
                    v9577 = v9356;
                    v9578 = v9359;
                    v9579 = v9324;
                    v9580 = v9338;
                    v9581 = v9348;
                    _pc = 9575u;
                } else {
                    _pc = 9362u;
                }
            }
            if (_pc == 9362u) {
                bool v9363 = (0u != v9351);
                if (v9363) {
                    _pc = 9365u;
                } else {
                    v9576 = v9361;
                    v9577 = v9356;
                    v9578 = 0u;
                    v9579 = v9324;
                    v9580 = v9338;
                    v9581 = v9348;
                    _pc = 9575u;
                }
            }
            if (_pc == 9365u) {
                uint v9366 = (2044u & v9361);
                uint64_t v9367 = uint64_t(v9323);
                uint64_t v9368 = (v9367 << 8ull);
                v9369 = uint(v9368);
                uint64_t v9370 = (v9368 >> 32ull);
                v9371 = uint(v9370);
                v9372 = (262144u | v9366);
                bool v9373 = (0u == v9324);
                if (v9373) {
                    _pc = 9375u;
                } else {
                    v9434 = v9324;
                    v9435 = v9348;
                    _pc = 9433u;
                }
            }
            if (_pc == 9375u) {
                v9376 = (52u | v9369);
                v9377 = (56u | v9369);
                uint v9378 = (v9376 >> 16u);
                uint v9379 = (v9371 & 255u);
                v9380 = (v9379 << 16u);
                uint v9381 = (v9378 | v9380);
                v9382 = min(v9381, 2097151u);
                uint v9383 = (v9382 << 3u);
                float4 v9384 = float4(asfloat(g_srv_t254.Load2(v9383)), 0.0f, 0.0f);
                float v9385 = v9384.x;
                float v9386 = v9384.y;
                uint v9387 = asuint(v9385);
                v9388 = asuint(v9386);
                v9389 = (v9387 & 2147483647u);
                bool v9390 = (v9389 == 0u);
                if (v9390) {
                    _pc = 9391u;
                } else {
                    _pc = 9395u;
                }
            }
            if (_pc == 9391u) {
                uint v9392 = (v9382 % 4095u);
                uint v9393 = (v9392 + 1u);
                uint v9394 = (v9393 << 2u);
                g_uav_u253.Store(v9394, v9382);
                _pc = 9395u;
            }
            if (_pc == 9395u) {
                uint v9396 = (v29 + v9389);
                v9397 = min(v9396, 2097151u);
                uint v9400 = (v9376 & 65535u);
                uint v9401 = (v9388 + v9400);
                float4 v9402 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9397)).Load(v9401)), 0.0f, 0.0f, 0.0f);
                float v9403 = v9402.x;
                v9404 = asuint(v9403);
                uint v9405 = (v9377 >> 16u);
                uint v9406 = (v9405 | v9380);
                v9407 = min(v9406, 2097151u);
                uint v9408 = (v9407 << 3u);
                float4 v9409 = float4(asfloat(g_srv_t254.Load2(v9408)), 0.0f, 0.0f);
                float v9410 = v9409.x;
                float v9411 = v9409.y;
                uint v9412 = asuint(v9410);
                v9413 = asuint(v9411);
                v9414 = (v9412 & 2147483647u);
                bool v9415 = (v9414 == 0u);
                if (v9415) {
                    _pc = 9416u;
                } else {
                    _pc = 9420u;
                }
            }
            if (_pc == 9416u) {
                uint v9417 = (v9407 % 4095u);
                uint v9418 = (v9417 + 1u);
                uint v9419 = (v9418 << 2u);
                g_uav_u253.Store(v9419, v9407);
                _pc = 9420u;
            }
            if (_pc == 9420u) {
                uint v9421 = (v29 + v9414);
                v9422 = min(v9421, 2097151u);
                uint v9425 = (v9377 & 65535u);
                uint v9426 = (v9413 + v9425);
                float4 v9427 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9422)).Load(v9426)), 0.0f, 0.0f, 0.0f);
                float v9428 = v9427.x;
                uint v9429 = asuint(v9428);
                uint v9430 = (v9404 >> 6u);
                uint v9431 = (v9429 >> 2u);
                v9432 = (v9430 - v9431);
                v9434 = v9432;
                v9435 = v9377;
                _pc = 9433u;
            }
            if (_pc == 9433u) {
                uint v9436 = (v9356 >> 3u);
                uint v9437 = (v9436 - v9434);
                uint v9438 = (v9437 << 2u);
                v9439 = (v9438 + v9369);
                bool v9440 = (v9439 < v9438);
                uint v9441 = (v9440 ? 1u : 0u);
                uint v9442 = (v9371 + v9441);
                uint v9443 = (v9439 >> 16u);
                uint v9444 = (v9442 & 255u);
                uint v9445 = (v9444 << 16u);
                uint v9446 = (v9443 | v9445);
                v9447 = min(v9446, 2097151u);
                uint v9448 = (v9447 << 3u);
                float4 v9449 = float4(asfloat(g_srv_t254.Load2(v9448)), 0.0f, 0.0f);
                float v9450 = v9449.x;
                float v9451 = v9449.y;
                uint v9452 = asuint(v9450);
                v9453 = asuint(v9451);
                v9454 = (v9452 & 2147483647u);
                bool v9455 = (v9454 == 0u);
                if (v9455) {
                    _pc = 9456u;
                } else {
                    _pc = 9460u;
                }
            }
            if (_pc == 9456u) {
                uint v9457 = (v9447 % 4095u);
                uint v9458 = (v9457 + 1u);
                uint v9459 = (v9458 << 2u);
                g_uav_u253.Store(v9459, v9447);
                _pc = 9460u;
            }
            if (_pc == 9460u) {
                uint v9461 = (v29 + v9454);
                v9462 = min(v9461, 2097151u);
                uint v9465 = (v9439 & 65535u);
                uint v9466 = (v9453 + v9465);
                float4 v9467 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9462)).Load(v9466)), 0.0f, 0.0f, 0.0f);
                float v9468 = v9467.x;
                v9469 = asuint(v9468);
                bool v9470 = (int(1u) > int(v9469));
                if (v9470) {
                    _pc = 9472u;
                } else {
                    v9576 = v9372;
                    v9577 = v9356;
                    v9578 = 3u;
                    v9579 = v9434;
                    v9580 = v9469;
                    v9581 = v9435;
                    _pc = 9575u;
                }
            }
            if (_pc == 9472u) {
                bool v9473 = (int(0u) < int(v9308));
                if (v9473) {
                    _pc = 9475u;
                } else {
                    v9571 = 0u;
                    v9572 = v9434;
                    v9573 = v9469;
                    _pc = 9570u;
                }
            }
            if (_pc == 9475u) {
                bool v9489 = (v9488 == 0u);
                if (v9489) {
                    _pc = 9490u;
                } else {
                    _pc = 9494u;
                }
            }
            if (_pc == 9490u) {
                uint v9491 = (v9481 % 4095u);
                uint v9492 = (v9491 + 1u);
                uint v9493 = (v9492 << 2u);
                g_uav_u253.Store(v9493, v9481);
                _pc = 9494u;
            }
            if (_pc == 9494u) {
                float4 v9501 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9496)).Load(v9500)), 0.0f, 0.0f, 0.0f);
                float v9502 = v9501.x;
                v9503 = asuint(v9502);
                bool v9514 = (v9513 == 0u);
                if (v9514) {
                    _pc = 9515u;
                } else {
                    _pc = 9519u;
                }
            }
            if (_pc == 9515u) {
                uint v9516 = (v9506 % 4095u);
                uint v9517 = (v9516 + 1u);
                uint v9518 = (v9517 << 2u);
                g_uav_u253.Store(v9518, v9506);
                _pc = 9519u;
            }
            if (_pc == 9519u) {
                float4 v9526 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9521)).Load(v9525)), 0.0f, 0.0f, 0.0f);
                float v9527 = v9526.x;
                v9528 = asuint(v9527);
                uint v9529 = (v9308 >> 3u);
                uint64_t v9530 = uint64_t(v9529);
                uint64_t v9531 = (v9530 << 6ull);
                uint v9532 = uint(v9531);
                uint64_t v9533 = (v9531 >> 32ull);
                uint v9534 = uint(v9533);
                v9535 = (v9478 + v9532);
                bool v9536 = (v9535 < v9478);
                uint v9537 = (v9255 + v9534);
                uint v9538 = (v9536 ? 1u : 0u);
                uint v9539 = (v9537 + v9538);
                uint v9540 = (v9535 >> 16u);
                uint v9541 = (v9539 & 255u);
                uint v9542 = (v9541 << 16u);
                uint v9543 = (v9540 | v9542);
                v9544 = min(v9543, 2097151u);
                uint v9545 = (v9544 << 3u);
                float4 v9546 = float4(asfloat(g_srv_t254.Load2(v9545)), 0.0f, 0.0f);
                float v9547 = v9546.x;
                float v9548 = v9546.y;
                uint v9549 = asuint(v9547);
                v9550 = asuint(v9548);
                v9551 = (v9549 & 2147483647u);
                bool v9552 = (v9551 == 0u);
                if (v9552) {
                    _pc = 9553u;
                } else {
                    _pc = 9557u;
                }
            }
            if (_pc == 9553u) {
                uint v9554 = (v9544 % 4095u);
                uint v9555 = (v9554 + 1u);
                uint v9556 = (v9555 << 2u);
                g_uav_u253.Store(v9556, v9544);
                _pc = 9557u;
            }
            if (_pc == 9557u) {
                uint v9558 = (v29 + v9551);
                v9559 = min(v9558, 2097151u);
                uint v9562 = (v9535 & 65535u);
                uint v9563 = (v9550 + v9562);
                float4 v9564 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9559)).Load(v9563)), 0.0f, 0.0f, 0.0f);
                float v9565 = v9564.x;
                v9566 = asuint(v9565);
                uint v9567 = (v9503 >> 6u);
                uint v9568 = (v9528 >> 2u);
                v9569 = (v9567 - v9568);
                v9571 = 4u;
                v9572 = v9569;
                v9573 = v9566;
                _pc = 9570u;
            }
            if (_pc == 9570u) {
                v9576 = v9372;
                v9577 = v9308;
                v9578 = v9571;
                v9579 = v9572;
                v9580 = v9573;
                v9581 = v9435;
                _pc = 9575u;
            }
            if (_pc == 9575u) {
                v9582 = (v9304 + 1u);
                bool v9583 = (v520 <= v9582);
                uint v9584 = (v9583 ? 1u : 0u);
                uint v9585 = (v9583 ? 0u : v9578);
                uint v9586 = (v9584 & 1u);
                bool v9587 = (4u == v9585);
                bool v9588 = (1u == v9586);
                v9589 = (v9587 ? v9298 : v9323);
                v9590 = (v9588 ? 4294967295u : 0u);
                v9591 = (v9587 ? 3u : v9585);
                v9592 = (v9587 ? v238 : v9311);
                v9593 = (v9587 ? v249 : v9313);
                v9594 = (v9587 ? v254 : v9316);
                v9595 = (v9587 ? v367 : v9312);
                v9596 = (v9587 ? v370 : v9314);
                v9597 = (v9587 ? v373 : v9321);
                v9598 = (v9587 ? 0u : v9308);
                bool v9599 = (3u == v9591);
                if (v9599) {
                    _pc = 9601u;
                } else {
                    v10851 = v9305;
                    v10852 = v9306;
                    v10853 = v9307;
                    v10854 = v9598;
                    v10855 = v9309;
                    v10856 = v9576;
                    v10857 = v9592;
                    v10858 = v9595;
                    v10859 = v9593;
                    v10860 = v9596;
                    v10861 = v9315;
                    v10862 = v9594;
                    v10863 = v9317;
                    v10864 = v9318;
                    v10865 = v9319;
                    v10866 = v9320;
                    v10867 = v9597;
                    v10868 = v9577;
                    v10869 = v9589;
                    v10870 = v9591;
                    v10871 = v9579;
                    v10872 = v9580;
                    v10873 = v9326;
                    v10874 = v9327;
                    v10875 = v9328;
                    v10876 = v9581;
                    _pc = 10850u;
                }
            }
            if (_pc == 9601u) {
                v9602 = asfloat(v9592);
                v9603 = (1.0f / v9602);
                uint v9604 = reversebits(1u);
                v9605 = uint64_t(v9589);
                uint64_t v9606 = (v9605 << 5ull);
                uint v9607 = uint(v9606);
                uint64_t v9608 = (v9606 >> 32ull);
                uint v9609 = uint(v9608);
                v9610 = asfloat(v9593);
                v9611 = (1.0f / v9610);
                v9612 = (6u & v9580);
                v9613 = asfloat(v9594);
                v9614 = (1.0f / v9613);
                v9615 = (v9607 + v9580);
                bool v9616 = (v9615 < v9607);
                uint v9617 = (v9616 ? 1u : 0u);
                uint v9618 = (v9609 + v9617);
                v9619 = asfloat(v9305);
                v9620 = asfloat(v9595);
                v9621 = asfloat(v9596);
                v9622 = asfloat(v9597);
                uint v9623 = (v9604 & 255u);
                uint64_t v9624 = uint64_t(v9623);
                uint64_t v9625 = (v9624 << 32ull);
                uint64_t v9626 = (v9625 << 8ull);
                uint64_t v9627 = uint64_t(v9615);
                uint64_t v9628 = uint64_t(v9618);
                uint64_t v9629 = (v9628 << 32ull);
                uint64_t v9630 = (v9627 | v9629);
                uint64_t v9631 = (v9630 >> 3ull);
                uint64_t v9632 = (v9631 << 6ull);
                uint64_t v9633 = (v9626 + v9632);
                v9634 = uint(v9633);
                uint64_t v9635 = (v9633 >> 32ull);
                v9636 = uint(v9635);
                uint v9637 = (v9634 >> 16u);
                uint v9638 = (v9636 & 255u);
                uint v9639 = (v9638 << 16u);
                uint v9640 = (v9637 | v9639);
                v9641 = min(v9640, 2097151u);
                uint v9642 = (v9641 << 3u);
                float4 v9643 = float4(asfloat(g_srv_t254.Load2(v9642)), 0.0f, 0.0f);
                float v9644 = v9643.x;
                float v9645 = v9643.y;
                uint v9646 = asuint(v9644);
                v9647 = asuint(v9645);
                v9648 = (v9646 & 2147483647u);
                bool v9649 = (v9648 == 0u);
                if (v9649) {
                    _pc = 9650u;
                } else {
                    _pc = 9654u;
                }
            }
            if (_pc == 9650u) {
                uint v9651 = (v9641 % 4095u);
                uint v9652 = (v9651 + 1u);
                uint v9653 = (v9652 << 2u);
                g_uav_u253.Store(v9653, v9641);
                _pc = 9654u;
            }
            if (_pc == 9654u) {
                v9655 = (v9648 != 0u);
                uint v9656 = (v29 + v9648);
                v9657 = min(v9656, 2097151u);
                uint v9660 = (v9634 & 65535u);
                v9661 = (v9647 + v9660);
                v9662 = (v9615 & 7u);
                uint v9663 = (v9615 & 6u);
                bool v9664 = (v9663 == 4u);
                v9665 = (v9662 < 4u);
                if (v9664) {
                    _pc = 9827u;
                } else {
                    _pc = 9666u;
                }
            }
            if (_pc == 9666u) {
                if (v9665) {
                    _pc = 9667u;
                } else {
                    v10169 = 2139095040u;
                    v10170 = 1065353216u;
                    v10171 = 0u;
                    v10172 = 0u;
                    _pc = 10168u;
                }
            }
            if (_pc == 9827u) {
                float4 v9828 = asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load4(v9661));
                float v9829 = v9828.x;
                v9830 = asuint(v9829);
                float v9831 = v9828.y;
                v9832 = asuint(v9831);
                float v9833 = v9828.z;
                v9834 = asuint(v9833);
                float v9835 = v9828.w;
                v9836 = asuint(v9835);
                bool v9837 = (v9662 == 5u);
                if (v9837) {
                    _pc = 9905u;
                } else {
                    _pc = 9838u;
                }
            }
            if (_pc == 9667u) {
                uint v9668 = (v9661 + 60u);
                float4 v9669 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load(v9668)), 0.0f, 0.0f, 0.0f);
                float v9670 = v9669.x;
                uint v9671 = asuint(v9670);
                uint v9672 = (v9662 << 3u);
                uint v9673 = (v9671 >> v9672);
                uint v9674 = (v9673 & 3u);
                uint v9675 = (v9673 >> 2u);
                uint v9676 = (v9675 & 3u);
                uint v9677 = (3u - v9674);
                uint v9678 = (v9677 - v9676);
                uint v9679 = (v9678 & 3u);
                bool v9680 = (v9662 == 0u);
                bool v9681 = (v9662 == 1u);
                bool v9682 = (v9662 == 2u);
                uint v9683 = (v9682 ? 1074u : 66u);
                uint v9684 = (v9681 ? 561u : v9683);
                uint v9685 = (v9680 ? 528u : v9684);
                uint v9686 = (v9679 << 2u);
                uint v9687 = (v9685 >> v9686);
                uint v9688 = (v9687 & 15u);
                uint v9689 = (v9688 * 12u);
                uint v9690 = (v9661 + v9689);
                float4 v9691 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load3(v9690)), 0.0f);
                float v9692 = v9691.x;
                float v9693 = v9691.y;
                float v9694 = v9691.z;
                float v9695 = (v9692 - v9620);
                float v9696 = (v9693 - v9621);
                float v9697 = (v9694 - v9622);
                uint v9698 = (v9674 << 2u);
                uint v9699 = (v9685 >> v9698);
                uint v9700 = (v9699 & 15u);
                uint v9701 = (v9700 * 12u);
                uint v9702 = (v9661 + v9701);
                float4 v9703 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load3(v9702)), 0.0f);
                float v9704 = v9703.x;
                float v9705 = v9703.y;
                float v9706 = v9703.z;
                float v9707 = (v9704 - v9620);
                float v9708 = (v9705 - v9621);
                float v9709 = (v9706 - v9622);
                uint v9710 = (v9676 << 2u);
                uint v9711 = (v9685 >> v9710);
                uint v9712 = (v9711 & 15u);
                uint v9713 = (v9712 * 12u);
                uint v9714 = (v9661 + v9713);
                float4 v9715 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load3(v9714)), 0.0f);
                float v9716 = v9715.x;
                float v9717 = v9715.y;
                float v9718 = v9715.z;
                float v9719 = (v9716 - v9620);
                float v9720 = (v9717 - v9621);
                float v9721 = (v9718 - v9622);
                float v9722 = abs(v9602);
                float v9723 = abs(v9610);
                float v9724 = abs(v9613);
                bool v9725 = (v9722 >= v9723);
                bool v9726 = (v9722 >= v9724);
                bool v9727 = (v9723 >= v9724);
                bool v9728 = (v9725 && v9726);
                bool v9729 = (v9725 != true);
                bool v9730 = (v9729 && v9727);
                float v9731 = (v9730 ? v9610 : v9613);
                float v9732 = (v9728 ? v9602 : v9731);
                bool v9733 = (v9732 < 0.0f);
                float v9734 = (v9730 ? v9613 : v9602);
                float v9735 = (v9728 ? v9610 : v9734);
                float v9736 = (v9730 ? v9602 : v9610);
                float v9737 = (v9728 ? v9613 : v9736);
                float v9738 = (v9733 ? v9737 : v9735);
                float v9739 = (v9733 ? v9735 : v9737);
                float v9740 = (v9730 ? v9611 : v9614);
                float v9741 = (v9728 ? v9603 : v9740);
                float v9742 = (v9738 * v9741);
                float v9743 = (v9739 * v9741);
                float v9744 = (v9730 ? v9697 : v9695);
                float v9745 = (v9728 ? v9696 : v9744);
                float v9746 = (v9730 ? v9695 : v9696);
                float v9747 = (v9728 ? v9697 : v9746);
                float v9748 = (v9733 ? v9747 : v9745);
                float v9749 = (v9733 ? v9745 : v9747);
                float v9750 = (v9730 ? v9696 : v9697);
                float v9751 = (v9728 ? v9695 : v9750);
                float v9752 = (v9742 * v9751);
                float v9753 = (v9748 - v9752);
                float v9754 = (v9743 * v9751);
                float v9755 = (v9749 - v9754);
                float v9756 = (v9741 * v9751);
                float v9757 = (v9730 ? v9709 : v9707);
                float v9758 = (v9728 ? v9708 : v9757);
                float v9759 = (v9730 ? v9707 : v9708);
                float v9760 = (v9728 ? v9709 : v9759);
                float v9761 = (v9733 ? v9760 : v9758);
                float v9762 = (v9733 ? v9758 : v9760);
                float v9763 = (v9730 ? v9708 : v9709);
                float v9764 = (v9728 ? v9707 : v9763);
                float v9765 = (v9742 * v9764);
                float v9766 = (v9761 - v9765);
                float v9767 = (v9743 * v9764);
                float v9768 = (v9762 - v9767);
                float v9769 = (v9741 * v9764);
                float v9770 = (v9730 ? v9721 : v9719);
                float v9771 = (v9728 ? v9720 : v9770);
                float v9772 = (v9730 ? v9719 : v9720);
                float v9773 = (v9728 ? v9721 : v9772);
                float v9774 = (v9733 ? v9773 : v9771);
                float v9775 = (v9733 ? v9771 : v9773);
                float v9776 = (v9730 ? v9720 : v9721);
                float v9777 = (v9728 ? v9719 : v9776);
                float v9778 = (v9742 * v9777);
                float v9779 = (v9774 - v9778);
                float v9780 = (v9743 * v9777);
                float v9781 = (v9775 - v9780);
                float v9782 = (v9741 * v9777);
                float v9783 = (v9779 * v9768);
                float v9784 = (v9781 * v9766);
                float v9785 = (v9783 - v9784);
                float v9786 = (v9753 * v9781);
                float v9787 = (v9755 * v9779);
                float v9788 = (v9786 - v9787);
                float v9789 = (v9766 * v9755);
                float v9790 = (v9768 * v9753);
                float v9791 = (v9789 - v9790);
                bool v9792 = (v9785 < 0.0f);
                bool v9793 = (v9788 < 0.0f);
                bool v9794 = (v9791 < 0.0f);
                bool v9795 = (v9792 || v9793);
                bool v9796 = (v9795 || v9794);
                bool v9797 = (v9785 > 0.0f);
                bool v9798 = (v9788 > 0.0f);
                bool v9799 = (v9791 > 0.0f);
                bool v9800 = (v9797 || v9798);
                bool v9801 = (v9800 || v9799);
                bool v9802 = (v9796 && v9801);
                bool v9803 = (v9802 != true);
                float v9804 = (v9788 + v9791);
                float v9805 = (v9785 + v9804);
                float v9806 = (v9785 * v9756);
                float v9807 = (v9788 * v9769);
                float v9808 = (v9806 + v9807);
                float v9809 = (v9791 * v9782);
                float v9810 = (v9808 + v9809);
                bool v9811 = (v9805 > 0.0f);
                bool v9812 = (v9810 >= 0.0f);
                bool v9813 = (v9811 && v9812);
                bool v9814 = (v9805 < 0.0f);
                bool v9815 = (v9810 <= 0.0f);
                bool v9816 = (v9814 && v9815);
                bool v9817 = (v9813 || v9816);
                bool v9818 = (v9803 && v9817);
                float v9819 = (v9818 ? v9810 : asfloat(0x7f800000u));
                v9820 = asuint(v9819);
                float v9821 = (v9818 ? v9805 : 1.0f);
                v9822 = asuint(v9821);
                float v9823 = (v9818 ? v9788 : 0.0f);
                v9824 = asuint(v9823);
                float v9825 = (v9818 ? v9791 : 0.0f);
                v9826 = asuint(v9825);
                v10169 = v9820;
                v10170 = v9822;
                v10171 = v9824;
                v10172 = v9826;
                _pc = 10168u;
            }
            if (_pc == 9838u) {
                uint v9839 = (v9661 + 16u);
                float4 v9840 = asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load4(v9839));
                float v9841 = v9840.x;
                uint v9842 = asuint(v9841);
                float v9843 = v9840.y;
                uint v9844 = asuint(v9843);
                float v9845 = v9840.z;
                uint v9846 = asuint(v9845);
                float v9847 = v9840.w;
                uint v9848 = asuint(v9847);
                uint v9849 = (v9661 + 32u);
                float4 v9850 = asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load4(v9849));
                float v9851 = v9850.x;
                uint v9852 = asuint(v9851);
                float v9853 = v9850.y;
                uint v9854 = asuint(v9853);
                float v9855 = v9850.z;
                uint v9856 = asuint(v9855);
                float v9857 = v9850.w;
                uint v9858 = asuint(v9857);
                uint v9859 = (v9661 + 48u);
                float4 v9860 = asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load4(v9859));
                float v9861 = v9860.x;
                uint v9862 = asuint(v9861);
                float v9863 = v9860.y;
                uint v9864 = asuint(v9863);
                float v9865 = v9860.z;
                uint v9866 = asuint(v9865);
                float v9867 = v9860.w;
                uint v9868 = asuint(v9867);
                v9869 = f16tof32(v9842);
                uint v9870 = (v9842 >> 16u);
                v9871 = f16tof32(v9870);
                v9872 = f16tof32(v9844);
                uint v9873 = (v9844 >> 16u);
                v9874 = f16tof32(v9873);
                v9875 = f16tof32(v9846);
                uint v9876 = (v9846 >> 16u);
                v9877 = f16tof32(v9876);
                v9878 = f16tof32(v9848);
                uint v9879 = (v9848 >> 16u);
                v9880 = f16tof32(v9879);
                v9881 = f16tof32(v9852);
                uint v9882 = (v9852 >> 16u);
                v9883 = f16tof32(v9882);
                v9884 = f16tof32(v9854);
                uint v9885 = (v9854 >> 16u);
                v9886 = f16tof32(v9885);
                v9887 = f16tof32(v9856);
                uint v9888 = (v9856 >> 16u);
                v9889 = f16tof32(v9888);
                v9890 = f16tof32(v9858);
                uint v9891 = (v9858 >> 16u);
                v9892 = f16tof32(v9891);
                v9893 = f16tof32(v9862);
                uint v9894 = (v9862 >> 16u);
                v9895 = f16tof32(v9894);
                v9896 = f16tof32(v9864);
                uint v9897 = (v9864 >> 16u);
                v9898 = f16tof32(v9897);
                v9899 = f16tof32(v9866);
                uint v9900 = (v9866 >> 16u);
                v9901 = f16tof32(v9900);
                v9902 = f16tof32(v9868);
                uint v9903 = (v9868 >> 16u);
                v9904 = f16tof32(v9903);
                v9971 = v9655;
                v9972 = v9869;
                v9973 = v9871;
                v9974 = v9872;
                v9975 = v9874;
                v9976 = v9875;
                v9977 = v9877;
                v9978 = v9878;
                v9979 = v9880;
                v9980 = v9881;
                v9981 = v9883;
                v9982 = v9884;
                v9983 = v9886;
                v9984 = v9887;
                v9985 = v9889;
                v9986 = v9890;
                v9987 = v9892;
                v9988 = v9893;
                v9989 = v9895;
                v9990 = v9896;
                v9991 = v9898;
                v9992 = v9899;
                v9993 = v9901;
                v9994 = v9902;
                v9995 = v9904;
                _pc = 9970u;
            }
            if (_pc == 9905u) {
                uint v9906 = (v9661 + 16u);
                float4 v9907 = asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load4(v9906));
                v9908 = v9907.x;
                v9909 = v9907.y;
                v9910 = v9907.z;
                v9911 = v9907.w;
                uint v9912 = (v9661 + 32u);
                float4 v9913 = asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load4(v9912));
                v9914 = v9913.x;
                v9915 = v9913.y;
                v9916 = v9913.z;
                v9917 = v9913.w;
                uint v9918 = (v9661 + 48u);
                float4 v9919 = asfloat(heap_rwbab(NonUniformResourceIndex(v9657)).Load4(v9918));
                v9920 = v9919.x;
                v9921 = v9919.y;
                v9922 = v9919.z;
                v9923 = v9919.w;
                v9924 = (v9634 + 64u);
                bool v9925 = (v9924 < v9634);
                uint v9926 = (v9925 ? 1u : 0u);
                uint v9927 = (v9636 + v9926);
                uint v9928 = (v9924 >> 16u);
                uint v9929 = (v9927 & 255u);
                uint v9930 = (v9929 << 16u);
                uint v9931 = (v9928 | v9930);
                v9932 = min(v9931, 2097151u);
                uint v9933 = (v9932 << 3u);
                float4 v9934 = float4(asfloat(g_srv_t254.Load2(v9933)), 0.0f, 0.0f);
                float v9935 = v9934.x;
                float v9936 = v9934.y;
                uint v9937 = asuint(v9935);
                v9938 = asuint(v9936);
                v9939 = (v9937 & 2147483647u);
                bool v9940 = (v9939 == 0u);
                if (v9940) {
                    _pc = 9941u;
                } else {
                    _pc = 9945u;
                }
            }
            if (_pc == 9941u) {
                uint v9942 = (v9932 % 4095u);
                uint v9943 = (v9942 + 1u);
                uint v9944 = (v9943 << 2u);
                g_uav_u253.Store(v9944, v9932);
                _pc = 9945u;
            }
            if (_pc == 9945u) {
                v9946 = (v9939 != 0u);
                uint v9947 = (v29 + v9939);
                v9948 = min(v9947, 2097151u);
                uint v9951 = (v9924 & 65535u);
                uint v9952 = (v9938 + v9951);
                float4 v9953 = asfloat(heap_rwbab(NonUniformResourceIndex(v9948)).Load4(v9952));
                v9954 = v9953.x;
                v9955 = v9953.y;
                v9956 = v9953.z;
                v9957 = v9953.w;
                uint v9958 = (v9952 + 16u);
                float4 v9959 = asfloat(heap_rwbab(NonUniformResourceIndex(v9948)).Load4(v9958));
                v9960 = v9959.x;
                v9961 = v9959.y;
                v9962 = v9959.z;
                v9963 = v9959.w;
                uint v9964 = (v9952 + 32u);
                float4 v9965 = asfloat(heap_rwbab(NonUniformResourceIndex(v9948)).Load4(v9964));
                v9966 = v9965.x;
                v9967 = v9965.y;
                v9968 = v9965.z;
                v9969 = v9965.w;
                v9971 = v9946;
                v9972 = v9908;
                v9973 = v9909;
                v9974 = v9910;
                v9975 = v9911;
                v9976 = v9914;
                v9977 = v9915;
                v9978 = v9916;
                v9979 = v9917;
                v9980 = v9920;
                v9981 = v9921;
                v9982 = v9922;
                v9983 = v9923;
                v9984 = v9954;
                v9985 = v9955;
                v9986 = v9956;
                v9987 = v9957;
                v9988 = v9960;
                v9989 = v9961;
                v9990 = v9962;
                v9991 = v9963;
                v9992 = v9966;
                v9993 = v9967;
                v9994 = v9968;
                v9995 = v9969;
                _pc = 9970u;
            }
            if (_pc == 9970u) {
                bool v9996 = (v9655 && v9971);
                float v9997 = max(v9603, asfloat(0xff7fffffu));
                float v9998 = min(v9997, asfloat(0x7f7fffffu));
                float v9999 = max(v9611, asfloat(0xff7fffffu));
                float v10000 = min(v9999, asfloat(0x7f7fffffu));
                float v10001 = max(v9614, asfloat(0xff7fffffu));
                float v10002 = min(v10001, asfloat(0x7f7fffffu));
                float v10003 = (v9972 - v9620);
                float v10004 = (v10003 * v9998);
                float v10005 = (v9975 - v9620);
                float v10006 = (v10005 * v9998);
                float v10007 = min(v10004, v10006);
                float v10008 = max(v10004, v10006);
                float v10009 = (v9973 - v9621);
                float v10010 = (v10009 * v10000);
                float v10011 = (v9976 - v9621);
                float v10012 = (v10011 * v10000);
                float v10013 = min(v10010, v10012);
                float v10014 = max(v10010, v10012);
                float v10015 = (v9974 - v9622);
                float v10016 = (v10015 * v10002);
                float v10017 = (v9977 - v9622);
                float v10018 = (v10017 * v10002);
                float v10019 = min(v10016, v10018);
                float v10020 = max(v10016, v10018);
                float v10021 = max(v10007, v10013);
                float v10022 = max(v10021, v10019);
                float v10023 = min(v10008, v10014);
                float v10024 = min(v10023, v10020);
                float v10025 = max(v10022, 0.0f);
                bool v10026 = (v10024 >= v10025);
                bool v10027 = (v10022 < v9619);
                uint v10028 = asuint(v9972);
                uint v10029 = (v10028 & 2147483647u);
                bool v10030 = (v10029 > 2139095040u);
                bool v10031 = (v10030 != true);
                bool v10032 = (v10026 && v10027);
                bool v10033 = (v10032 && v10031);
                bool v10034 = (v9830 != 4294967295u);
                bool v10035 = (v10033 && v10034);
                bool v10036 = (v10035 && v9655);
                uint v10037 = (v10036 ? v9830 : 4294967295u);
                float v10038 = (v10036 ? v10022 : asfloat(0x7f800000u));
                float v10039 = (v9978 - v9620);
                float v10040 = (v10039 * v9998);
                float v10041 = (v9981 - v9620);
                float v10042 = (v10041 * v9998);
                float v10043 = min(v10040, v10042);
                float v10044 = max(v10040, v10042);
                float v10045 = (v9979 - v9621);
                float v10046 = (v10045 * v10000);
                float v10047 = (v9982 - v9621);
                float v10048 = (v10047 * v10000);
                float v10049 = min(v10046, v10048);
                float v10050 = max(v10046, v10048);
                float v10051 = (v9980 - v9622);
                float v10052 = (v10051 * v10002);
                float v10053 = (v9983 - v9622);
                float v10054 = (v10053 * v10002);
                float v10055 = min(v10052, v10054);
                float v10056 = max(v10052, v10054);
                float v10057 = max(v10043, v10049);
                float v10058 = max(v10057, v10055);
                float v10059 = min(v10044, v10050);
                float v10060 = min(v10059, v10056);
                float v10061 = max(v10058, 0.0f);
                bool v10062 = (v10060 >= v10061);
                bool v10063 = (v10058 < v9619);
                uint v10064 = asuint(v9978);
                uint v10065 = (v10064 & 2147483647u);
                bool v10066 = (v10065 > 2139095040u);
                bool v10067 = (v10066 != true);
                bool v10068 = (v10062 && v10063);
                bool v10069 = (v10068 && v10067);
                bool v10070 = (v9832 != 4294967295u);
                bool v10071 = (v10069 && v10070);
                bool v10072 = (v10071 && v9655);
                uint v10073 = (v10072 ? v9832 : 4294967295u);
                float v10074 = (v10072 ? v10058 : asfloat(0x7f800000u));
                float v10075 = (v9984 - v9620);
                float v10076 = (v10075 * v9998);
                float v10077 = (v9987 - v9620);
                float v10078 = (v10077 * v9998);
                float v10079 = min(v10076, v10078);
                float v10080 = max(v10076, v10078);
                float v10081 = (v9985 - v9621);
                float v10082 = (v10081 * v10000);
                float v10083 = (v9988 - v9621);
                float v10084 = (v10083 * v10000);
                float v10085 = min(v10082, v10084);
                float v10086 = max(v10082, v10084);
                float v10087 = (v9986 - v9622);
                float v10088 = (v10087 * v10002);
                float v10089 = (v9989 - v9622);
                float v10090 = (v10089 * v10002);
                float v10091 = min(v10088, v10090);
                float v10092 = max(v10088, v10090);
                float v10093 = max(v10079, v10085);
                float v10094 = max(v10093, v10091);
                float v10095 = min(v10080, v10086);
                float v10096 = min(v10095, v10092);
                float v10097 = max(v10094, 0.0f);
                bool v10098 = (v10096 >= v10097);
                bool v10099 = (v10094 < v9619);
                uint v10100 = asuint(v9984);
                uint v10101 = (v10100 & 2147483647u);
                bool v10102 = (v10101 > 2139095040u);
                bool v10103 = (v10102 != true);
                bool v10104 = (v10098 && v10099);
                bool v10105 = (v10104 && v10103);
                bool v10106 = (v9834 != 4294967295u);
                bool v10107 = (v10105 && v10106);
                bool v10108 = (v10107 && v9996);
                uint v10109 = (v10108 ? v9834 : 4294967295u);
                float v10110 = (v10108 ? v10094 : asfloat(0x7f800000u));
                float v10111 = (v9990 - v9620);
                float v10112 = (v10111 * v9998);
                float v10113 = (v9993 - v9620);
                float v10114 = (v10113 * v9998);
                float v10115 = min(v10112, v10114);
                float v10116 = max(v10112, v10114);
                float v10117 = (v9991 - v9621);
                float v10118 = (v10117 * v10000);
                float v10119 = (v9994 - v9621);
                float v10120 = (v10119 * v10000);
                float v10121 = min(v10118, v10120);
                float v10122 = max(v10118, v10120);
                float v10123 = (v9992 - v9622);
                float v10124 = (v10123 * v10002);
                float v10125 = (v9995 - v9622);
                float v10126 = (v10125 * v10002);
                float v10127 = min(v10124, v10126);
                float v10128 = max(v10124, v10126);
                float v10129 = max(v10115, v10121);
                float v10130 = max(v10129, v10127);
                float v10131 = min(v10116, v10122);
                float v10132 = min(v10131, v10128);
                float v10133 = max(v10130, 0.0f);
                bool v10134 = (v10132 >= v10133);
                bool v10135 = (v10130 < v9619);
                uint v10136 = asuint(v9990);
                uint v10137 = (v10136 & 2147483647u);
                bool v10138 = (v10137 > 2139095040u);
                bool v10139 = (v10138 != true);
                bool v10140 = (v10134 && v10135);
                bool v10141 = (v10140 && v10139);
                bool v10142 = (v9836 != 4294967295u);
                bool v10143 = (v10141 && v10142);
                bool v10144 = (v10143 && v9996);
                uint v10145 = (v10144 ? v9836 : 4294967295u);
                float v10146 = (v10144 ? v10130 : asfloat(0x7f800000u));
                bool v10147 = (v10074 < v10038);
                float v10148 = (v10147 ? v10074 : v10038);
                float v10149 = (v10147 ? v10038 : v10074);
                uint v10150 = (v10147 ? v10073 : v10037);
                uint v10151 = (v10147 ? v10037 : v10073);
                bool v10152 = (v10146 < v10110);
                float v10153 = (v10152 ? v10146 : v10110);
                float v10154 = (v10152 ? v10110 : v10146);
                uint v10155 = (v10152 ? v10145 : v10109);
                uint v10156 = (v10152 ? v10109 : v10145);
                bool v10157 = (v10153 < v10148);
                float v10158 = (v10157 ? v10148 : v10153);
                v10159 = (v10157 ? v10155 : v10150);
                uint v10160 = (v10157 ? v10150 : v10155);
                bool v10161 = (v10154 < v10149);
                float v10162 = (v10161 ? v10154 : v10149);
                uint v10163 = (v10161 ? v10156 : v10151);
                v10164 = (v10161 ? v10151 : v10156);
                bool v10165 = (v10158 < v10162);
                v10166 = (v10165 ? v10160 : v10163);
                v10167 = (v10165 ? v10163 : v10160);
                v10169 = v10159;
                v10170 = v10166;
                v10171 = v10167;
                v10172 = v10164;
                _pc = 10168u;
            }
            if (_pc == 10168u) {
                v10173 = (7u & v9580);
                bool v10174 = (4u != v9612);
                if (v10174) {
                    _pc = 10176u;
                } else {
                    v10236 = v9307;
                    v10237 = v9598;
                    v10238 = v9592;
                    v10239 = v9595;
                    v10240 = v9593;
                    v10241 = v9596;
                    v10242 = v9594;
                    v10243 = v9317;
                    v10244 = v9318;
                    v10245 = v9319;
                    v10246 = v9320;
                    v10247 = v9597;
                    _pc = 10235u;
                }
            }
            if (_pc == 10176u) {
                uint v10177 = (v9580 >> 3u);
                uint64_t v10178 = (v9605 << 8ull);
                uint v10179 = uint(v10178);
                uint64_t v10180 = (v10178 >> 32ull);
                uint v10181 = uint(v10180);
                uint64_t v10182 = uint64_t(v10177);
                uint64_t v10183 = (v10182 << 6ull);
                uint v10184 = uint(v10183);
                uint64_t v10185 = (v10183 >> 32ull);
                uint v10186 = uint(v10185);
                uint v10187 = (v10179 + v10184);
                bool v10188 = (v10187 < v10179);
                uint v10189 = (v10181 + v10186);
                uint v10190 = (v10188 ? 1u : 0u);
                uint v10191 = (v10189 + v10190);
                v10192 = (6u == v10173);
                v10193 = (48u | v10187);
                v10194 = (v10192 ? v238 : v9592);
                v10195 = (v10192 ? v249 : v9593);
                uint v10196 = (v10193 >> 16u);
                uint v10197 = (v10191 & 255u);
                uint v10198 = (v10197 << 16u);
                uint v10199 = (v10196 | v10198);
                v10200 = min(v10199, 2097151u);
                uint v10201 = (v10200 << 3u);
                float4 v10202 = float4(asfloat(g_srv_t254.Load2(v10201)), 0.0f, 0.0f);
                float v10203 = v10202.x;
                float v10204 = v10202.y;
                uint v10205 = asuint(v10203);
                v10206 = asuint(v10204);
                v10207 = (v10205 & 2147483647u);
                bool v10208 = (v10207 == 0u);
                if (v10208) {
                    _pc = 10209u;
                } else {
                    _pc = 10213u;
                }
            }
            if (_pc == 10209u) {
                uint v10210 = (v10200 % 4095u);
                uint v10211 = (v10210 + 1u);
                uint v10212 = (v10211 << 2u);
                g_uav_u253.Store(v10212, v10200);
                _pc = 10213u;
            }
            if (_pc == 10213u) {
                uint v10214 = (v29 + v10207);
                v10215 = min(v10214, 2097151u);
                uint v10218 = (v10193 & 65535u);
                uint v10219 = (v10206 + v10218);
                float4 v10220 = asfloat(heap_rwbab(NonUniformResourceIndex(v10215)).Load4(v10219));
                float v10221 = v10220.x;
                v10222 = asuint(v10221);
                float v10223 = v10220.y;
                v10224 = asuint(v10223);
                float v10225 = v10220.z;
                v10226 = asuint(v10225);
                float v10227 = v10220.w;
                v10228 = asuint(v10227);
                v10229 = (v10192 ? v254 : v9594);
                v10230 = (v10192 ? v367 : v9595);
                v10231 = (v10192 ? v370 : v9596);
                v10232 = (v10192 ? v373 : v9597);
                v10233 = (v10192 ? v9580 : v9598);
                v10234 = (v10192 ? v9307 : v9580);
                v10236 = v10234;
                v10237 = v10233;
                v10238 = v10194;
                v10239 = v10230;
                v10240 = v10195;
                v10241 = v10231;
                v10242 = v10229;
                v10243 = v10222;
                v10244 = v10224;
                v10245 = v10226;
                v10246 = v10228;
                v10247 = v10232;
                _pc = 10235u;
            }
            if (_pc == 10235u) {
                bool v10248 = (v9328 < v9327);
                v10249 = (v10248 ? v9328 : v9327);
                bool v10250 = (v10249 < v9326);
                v10251 = (v10250 ? v10249 : v9326);
                bool v10252 = (4294967295u != v10251);
                if (v10252) {
                    _pc = 10254u;
                } else {
                    v10290 = v9576;
                    _pc = 10289u;
                }
            }
            if (_pc == 10254u) {
                bool v10255 = (v9328 > v9327);
                v10256 = (v10255 ? v9328 : v9327);
                bool v10257 = (v10256 < v9326);
                uint v10258 = (v10257 ? v10256 : v9326);
                bool v10259 = (v10249 > v10258);
                v10260 = (v10259 ? v10249 : v10258);
                bool v10261 = (4294967295u != v10260);
                if (v10261) {
                    _pc = 10263u;
                } else {
                    v10283 = v9576;
                    _pc = 10282u;
                }
            }
            if (_pc == 10263u) {
                bool v10264 = (v10256 > v9326);
                uint v10265 = (v10264 ? v10256 : v9326);
                bool v10266 = (4294967295u != v10265);
                uint v10267 = (128u + v9576);
                v10268 = (v10266 ? v10267 : v9576);
                uint v10269 = (v10265 & 536870911u);
                v10270 = (v10266 ? v10269 : v10265);
                uint v10271 = (2044u & v10268);
                v10272 = (v10266 ? v10271 : v9327);
                if (v10266) {
                    _pc = 10273u;
                } else {
                    _pc = 10276u;
                }
            }
            if (_pc == 10273u) {
                uint v10274 = (v10272 >> 2u);
                uint v10275 = v10274;
                lds[v10275] = v10270;
                _pc = 10276u;
            }
            if (_pc == 10276u) {
                v10277 = (128u + v10268);
                uint v10278 = (v10260 & 536870911u);
                uint v10279 = (2044u & v10277);
                uint v10280 = (v10279 >> 2u);
                uint v10281 = v10280;
                lds[v10281] = v10278;
                v10283 = v10277;
                _pc = 10282u;
            }
            if (_pc == 10282u) {
                v10284 = (128u + v10283);
                uint v10285 = (v10251 & 536870911u);
                uint v10286 = (2044u & v10284);
                uint v10287 = (v10286 >> 2u);
                uint v10288 = v10287;
                lds[v10288] = v10285;
                v10290 = v10284;
                _pc = 10289u;
            }
            if (_pc == 10289u) {
                bool v10291 = (6u == v9612);
                if (v10291) {
                    _pc = 10293u;
                } else {
                    v10679 = v10290;
                    v10680 = v10238;
                    v10681 = v10239;
                    v10682 = v10240;
                    v10683 = v10241;
                    v10684 = v9315;
                    v10685 = v10242;
                    v10686 = v10247;
                    v10687 = v9577;
                    v10688 = v9589;
                    v10689 = v9579;
                    v10690 = v9580;
                    v10691 = v10173;
                    _pc = 10678u;
                }
            }
            if (_pc == 10293u) {
                v10294 = (16777215u < v10243);
                v10295 = (7u != v10173);
                bool v10296 = (v10295 != true);
                bool v10297 = (v10294 ? v10296 : true);
                if (v10297) {
                    v10665 = v10290;
                    v10666 = v10238;
                    v10667 = v10239;
                    v10668 = v10240;
                    v10669 = v10241;
                    v10670 = v9315;
                    v10671 = v10242;
                    v10672 = v10247;
                    v10673 = v9577;
                    v10674 = v9589;
                    v10675 = 8u;
                    v10676 = v9579;
                    v10677 = 4294967295u;
                    _pc = 10664u;
                } else {
                    _pc = 10298u;
                }
            }
            if (_pc == 10298u) {
                uint v10299 = (v9580 >> 3u);
                uint64_t v10300 = uint64_t(v10299);
                uint64_t v10301 = (v10300 << 6ull);
                uint v10302 = uint(v10301);
                uint64_t v10303 = (v10301 >> 32ull);
                uint v10304 = uint(v10303);
                v10305 = (v10302 + v9254);
                bool v10306 = (v10305 < v10302);
                v10307 = (1073741823u & v10245);
                bool v10308 = (v10295 && v10306);
                bool v10309 = (v10294 && v10308);
                uint v10310 = (v9255 + v10304);
                uint v10311 = (v10309 ? 1u : 0u);
                v10312 = (v10310 + v10311);
                uint v10313 = (v10290 << 13u);
                v10314 = (1073741823u != v10307);
                uint v10315 = (v10313 & 4293918720u);
                v10316 = (v10315 | v10290);
                v10317 = (v10305 + 64u);
                bool v10318 = (v10317 < v10305);
                uint v10319 = (v10318 ? 1u : 0u);
                uint v10320 = (v10312 + v10319);
                uint v10321 = (v10317 >> 16u);
                uint v10322 = (v10320 & 255u);
                uint v10323 = (v10322 << 16u);
                uint v10324 = (v10321 | v10323);
                v10325 = min(v10324, 2097151u);
                uint v10326 = (v10325 << 3u);
                float4 v10327 = float4(asfloat(g_srv_t254.Load2(v10326)), 0.0f, 0.0f);
                float v10328 = v10327.x;
                float v10329 = v10327.y;
                uint v10330 = asuint(v10328);
                v10331 = asuint(v10329);
                v10332 = (v10330 & 2147483647u);
                bool v10333 = (v10332 == 0u);
                if (v10333) {
                    _pc = 10334u;
                } else {
                    _pc = 10338u;
                }
            }
            if (_pc == 10334u) {
                uint v10335 = (v10325 % 4095u);
                uint v10336 = (v10335 + 1u);
                uint v10337 = (v10336 << 2u);
                g_uav_u253.Store(v10337, v10325);
                _pc = 10338u;
            }
            if (_pc == 10338u) {
                uint v10339 = (v29 + v10332);
                v10340 = min(v10339, 2097151u);
                uint v10343 = (v10317 & 65535u);
                uint v10344 = (v10331 + v10343);
                float4 v10345 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10340)).Load3(v10344)), 0.0f);
                v10346 = v10345.x;
                v10347 = v10345.y;
                v10348 = v10345.z;
                bool v10349 = (v10295 && v10314);
                bool v10350 = (v10294 && v10349);
                v10351 = (v10350 ? v10307 : 4294967295u);
                bool v10352 = (int(4294967295u) < int(v10245));
                if (v10352) {
                    _pc = 10354u;
                } else {
                    v10637 = v10238;
                    v10638 = v10239;
                    v10639 = v10240;
                    v10640 = v10241;
                    v10641 = v10242;
                    v10642 = v10247;
                    _pc = 10636u;
                }
            }
            if (_pc == 10354u) {
                v10355 = (v10305 + 76u);
                bool v10356 = (v10355 < v10305);
                uint v10357 = (v10356 ? 1u : 0u);
                uint v10358 = (v10312 + v10357);
                uint v10359 = (v10355 >> 16u);
                uint v10360 = (v10358 & 255u);
                uint v10361 = (v10360 << 16u);
                uint v10362 = (v10359 | v10361);
                v10363 = min(v10362, 2097151u);
                uint v10364 = (v10363 << 3u);
                float4 v10365 = float4(asfloat(g_srv_t254.Load2(v10364)), 0.0f, 0.0f);
                float v10366 = v10365.x;
                float v10367 = v10365.y;
                uint v10368 = asuint(v10366);
                v10369 = asuint(v10367);
                v10370 = (v10368 & 2147483647u);
                bool v10371 = (v10370 == 0u);
                if (v10371) {
                    _pc = 10372u;
                } else {
                    _pc = 10376u;
                }
            }
            if (_pc == 10372u) {
                uint v10373 = (v10363 % 4095u);
                uint v10374 = (v10373 + 1u);
                uint v10375 = (v10374 << 2u);
                g_uav_u253.Store(v10375, v10363);
                _pc = 10376u;
            }
            if (_pc == 10376u) {
                uint v10377 = (v29 + v10370);
                v10378 = min(v10377, 2097151u);
                uint v10381 = (v10355 & 65535u);
                uint v10382 = (v10369 + v10381);
                float4 v10383 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10378)).Load(v10382)), 0.0f, 0.0f, 0.0f);
                v10384 = v10383.x;
                v10385 = (v10305 + 80u);
                bool v10386 = (v10385 < v10305);
                uint v10387 = (v10386 ? 1u : 0u);
                uint v10388 = (v10312 + v10387);
                uint v10389 = (v10385 >> 16u);
                uint v10390 = (v10388 & 255u);
                uint v10391 = (v10390 << 16u);
                uint v10392 = (v10389 | v10391);
                v10393 = min(v10392, 2097151u);
                uint v10394 = (v10393 << 3u);
                float4 v10395 = float4(asfloat(g_srv_t254.Load2(v10394)), 0.0f, 0.0f);
                float v10396 = v10395.x;
                float v10397 = v10395.y;
                uint v10398 = asuint(v10396);
                v10399 = asuint(v10397);
                v10400 = (v10398 & 2147483647u);
                bool v10401 = (v10400 == 0u);
                if (v10401) {
                    _pc = 10402u;
                } else {
                    _pc = 10406u;
                }
            }
            if (_pc == 10402u) {
                uint v10403 = (v10393 % 4095u);
                uint v10404 = (v10403 + 1u);
                uint v10405 = (v10404 << 2u);
                g_uav_u253.Store(v10405, v10393);
                _pc = 10406u;
            }
            if (_pc == 10406u) {
                uint v10407 = (v29 + v10400);
                v10408 = min(v10407, 2097151u);
                uint v10411 = (v10385 & 65535u);
                uint v10412 = (v10399 + v10411);
                float4 v10413 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10408)).Load(v10412)), 0.0f, 0.0f, 0.0f);
                v10414 = v10413.x;
                v10415 = (v10305 + 84u);
                bool v10416 = (v10415 < v10305);
                uint v10417 = (v10416 ? 1u : 0u);
                uint v10418 = (v10312 + v10417);
                uint v10419 = (v10415 >> 16u);
                uint v10420 = (v10418 & 255u);
                uint v10421 = (v10420 << 16u);
                uint v10422 = (v10419 | v10421);
                v10423 = min(v10422, 2097151u);
                uint v10424 = (v10423 << 3u);
                float4 v10425 = float4(asfloat(g_srv_t254.Load2(v10424)), 0.0f, 0.0f);
                float v10426 = v10425.x;
                float v10427 = v10425.y;
                uint v10428 = asuint(v10426);
                v10429 = asuint(v10427);
                v10430 = (v10428 & 2147483647u);
                bool v10431 = (v10430 == 0u);
                if (v10431) {
                    _pc = 10432u;
                } else {
                    _pc = 10436u;
                }
            }
            if (_pc == 10432u) {
                uint v10433 = (v10423 % 4095u);
                uint v10434 = (v10433 + 1u);
                uint v10435 = (v10434 << 2u);
                g_uav_u253.Store(v10435, v10423);
                _pc = 10436u;
            }
            if (_pc == 10436u) {
                uint v10437 = (v29 + v10430);
                v10438 = min(v10437, 2097151u);
                uint v10441 = (v10415 & 65535u);
                uint v10442 = (v10429 + v10441);
                float4 v10443 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10438)).Load(v10442)), 0.0f, 0.0f, 0.0f);
                v10444 = v10443.x;
                v10445 = (v10305 + 88u);
                bool v10446 = (v10445 < v10305);
                uint v10447 = (v10446 ? 1u : 0u);
                uint v10448 = (v10312 + v10447);
                uint v10449 = (v10445 >> 16u);
                uint v10450 = (v10448 & 255u);
                uint v10451 = (v10450 << 16u);
                uint v10452 = (v10449 | v10451);
                v10453 = min(v10452, 2097151u);
                uint v10454 = (v10453 << 3u);
                float4 v10455 = float4(asfloat(g_srv_t254.Load2(v10454)), 0.0f, 0.0f);
                float v10456 = v10455.x;
                float v10457 = v10455.y;
                uint v10458 = asuint(v10456);
                v10459 = asuint(v10457);
                v10460 = (v10458 & 2147483647u);
                bool v10461 = (v10460 == 0u);
                if (v10461) {
                    _pc = 10462u;
                } else {
                    _pc = 10466u;
                }
            }
            if (_pc == 10462u) {
                uint v10463 = (v10453 % 4095u);
                uint v10464 = (v10463 + 1u);
                uint v10465 = (v10464 << 2u);
                g_uav_u253.Store(v10465, v10453);
                _pc = 10466u;
            }
            if (_pc == 10466u) {
                uint v10467 = (v29 + v10460);
                v10468 = min(v10467, 2097151u);
                uint v10471 = (v10445 & 65535u);
                uint v10472 = (v10459 + v10471);
                float4 v10473 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10468)).Load(v10472)), 0.0f, 0.0f, 0.0f);
                v10474 = v10473.x;
                v10475 = (v10305 + 92u);
                bool v10476 = (v10475 < v10305);
                uint v10477 = (v10476 ? 1u : 0u);
                uint v10478 = (v10312 + v10477);
                uint v10479 = (v10475 >> 16u);
                uint v10480 = (v10478 & 255u);
                uint v10481 = (v10480 << 16u);
                uint v10482 = (v10479 | v10481);
                v10483 = min(v10482, 2097151u);
                uint v10484 = (v10483 << 3u);
                float4 v10485 = float4(asfloat(g_srv_t254.Load2(v10484)), 0.0f, 0.0f);
                float v10486 = v10485.x;
                float v10487 = v10485.y;
                uint v10488 = asuint(v10486);
                v10489 = asuint(v10487);
                v10490 = (v10488 & 2147483647u);
                bool v10491 = (v10490 == 0u);
                if (v10491) {
                    _pc = 10492u;
                } else {
                    _pc = 10496u;
                }
            }
            if (_pc == 10492u) {
                uint v10493 = (v10483 % 4095u);
                uint v10494 = (v10493 + 1u);
                uint v10495 = (v10494 << 2u);
                g_uav_u253.Store(v10495, v10483);
                _pc = 10496u;
            }
            if (_pc == 10496u) {
                uint v10497 = (v29 + v10490);
                v10498 = min(v10497, 2097151u);
                uint v10501 = (v10475 & 65535u);
                uint v10502 = (v10489 + v10501);
                float4 v10503 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10498)).Load2(v10502)), 0.0f, 0.0f);
                v10504 = v10503.x;
                v10505 = v10503.y;
                v10506 = (v10305 + 100u);
                bool v10507 = (v10506 < v10305);
                uint v10508 = (v10507 ? 1u : 0u);
                uint v10509 = (v10312 + v10508);
                uint v10510 = (v10506 >> 16u);
                uint v10511 = (v10509 & 255u);
                uint v10512 = (v10511 << 16u);
                uint v10513 = (v10510 | v10512);
                v10514 = min(v10513, 2097151u);
                uint v10515 = (v10514 << 3u);
                float4 v10516 = float4(asfloat(g_srv_t254.Load2(v10515)), 0.0f, 0.0f);
                float v10517 = v10516.x;
                float v10518 = v10516.y;
                uint v10519 = asuint(v10517);
                v10520 = asuint(v10518);
                v10521 = (v10519 & 2147483647u);
                bool v10522 = (v10521 == 0u);
                if (v10522) {
                    _pc = 10523u;
                } else {
                    _pc = 10527u;
                }
            }
            if (_pc == 10523u) {
                uint v10524 = (v10514 % 4095u);
                uint v10525 = (v10524 + 1u);
                uint v10526 = (v10525 << 2u);
                g_uav_u253.Store(v10526, v10514);
                _pc = 10527u;
            }
            if (_pc == 10527u) {
                uint v10528 = (v29 + v10521);
                v10529 = min(v10528, 2097151u);
                uint v10532 = (v10506 & 65535u);
                uint v10533 = (v10520 + v10532);
                float4 v10534 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10529)).Load(v10533)), 0.0f, 0.0f, 0.0f);
                v10535 = v10534.x;
                v10536 = (v10305 + 104u);
                bool v10537 = (v10536 < v10305);
                uint v10538 = (v10537 ? 1u : 0u);
                uint v10539 = (v10312 + v10538);
                uint v10540 = (v10536 >> 16u);
                uint v10541 = (v10539 & 255u);
                uint v10542 = (v10541 << 16u);
                uint v10543 = (v10540 | v10542);
                v10544 = min(v10543, 2097151u);
                uint v10545 = (v10544 << 3u);
                float4 v10546 = float4(asfloat(g_srv_t254.Load2(v10545)), 0.0f, 0.0f);
                float v10547 = v10546.x;
                float v10548 = v10546.y;
                uint v10549 = asuint(v10547);
                v10550 = asuint(v10548);
                v10551 = (v10549 & 2147483647u);
                bool v10552 = (v10551 == 0u);
                if (v10552) {
                    _pc = 10553u;
                } else {
                    _pc = 10557u;
                }
            }
            if (_pc == 10553u) {
                uint v10554 = (v10544 % 4095u);
                uint v10555 = (v10554 + 1u);
                uint v10556 = (v10555 << 2u);
                g_uav_u253.Store(v10556, v10544);
                _pc = 10557u;
            }
            if (_pc == 10557u) {
                uint v10558 = (v29 + v10551);
                v10559 = min(v10558, 2097151u);
                uint v10562 = (v10536 & 65535u);
                uint v10563 = (v10550 + v10562);
                float4 v10564 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10559)).Load(v10563)), 0.0f, 0.0f, 0.0f);
                v10565 = v10564.x;
                v10566 = (v10305 + 108u);
                bool v10567 = (v10566 < v10305);
                uint v10568 = (v10567 ? 1u : 0u);
                uint v10569 = (v10312 + v10568);
                uint v10570 = (v10566 >> 16u);
                uint v10571 = (v10569 & 255u);
                uint v10572 = (v10571 << 16u);
                uint v10573 = (v10570 | v10572);
                v10574 = min(v10573, 2097151u);
                uint v10575 = (v10574 << 3u);
                float4 v10576 = float4(asfloat(g_srv_t254.Load2(v10575)), 0.0f, 0.0f);
                float v10577 = v10576.x;
                float v10578 = v10576.y;
                uint v10579 = asuint(v10577);
                v10580 = asuint(v10578);
                v10581 = (v10579 & 2147483647u);
                bool v10582 = (v10581 == 0u);
                if (v10582) {
                    _pc = 10583u;
                } else {
                    _pc = 10587u;
                }
            }
            if (_pc == 10583u) {
                uint v10584 = (v10574 % 4095u);
                uint v10585 = (v10584 + 1u);
                uint v10586 = (v10585 << 2u);
                g_uav_u253.Store(v10586, v10574);
                _pc = 10587u;
            }
            if (_pc == 10587u) {
                uint v10588 = (v29 + v10581);
                v10589 = min(v10588, 2097151u);
                uint v10592 = (v10566 & 65535u);
                uint v10593 = (v10580 + v10592);
                float4 v10594 = float4(asfloat(heap_rwbab(NonUniformResourceIndex(v10589)).Load(v10593)), 0.0f, 0.0f, 0.0f);
                float v10595 = v10594.x;
                float v10596 = (v10384 * v366);
                float v10600 = (v10384 * v233);
                float v10604 = (v10474 * v366);
                float v10608 = (v10474 * v233);
                float v10611 = (v10535 * v366);
                float v10615 = (v10535 * v233);
                float v10618 = mad(v10414, v369, v10596);
                float v10619 = mad(v10504, v369, v10604);
                float v10620 = mad(v10414, v245, v10600);
                float v10621 = mad(v10504, v245, v10608);
                float v10622 = mad(v10565, v369, v10611);
                float v10623 = mad(v10565, v245, v10615);
                float v10624 = mad(v10444, v372, v10618);
                v10625 = asuint(v10624);
                float v10626 = mad(v10505, v372, v10619);
                v10627 = asuint(v10626);
                float v10628 = mad(v10444, v253, v10620);
                v10629 = asuint(v10628);
                float v10630 = mad(v10595, v372, v10622);
                v10631 = asuint(v10630);
                float v10632 = mad(v10505, v253, v10621);
                v10633 = asuint(v10632);
                float v10634 = mad(v10595, v253, v10623);
                v10635 = asuint(v10634);
                v10637 = v10629;
                v10638 = v10625;
                v10639 = v10633;
                v10640 = v10627;
                v10641 = v10635;
                v10642 = v10631;
                _pc = 10636u;
            }
            if (_pc == 10636u) {
                float v10643 = asfloat(v10638);
                float v10644 = (v10643 + v10346);
                v10645 = asuint(v10644);
                uint v10646 = (v10244 >> 24u);
                float v10647 = asfloat(v10640);
                float v10648 = (v10647 + v10347);
                v10649 = asuint(v10648);
                float v10650 = asfloat(v10642);
                float v10651 = (v10650 + v10348);
                v10652 = asuint(v10651);
                uint v10653 = (2u & v10646);
                uint v10654 = (4294967293u & v9315);
                uint v10655 = (v10653 | v10654);
                uint v10656 = (4294967235u & v10655);
                uint v10657 = (32u | v10656);
                uint v10658 = (v10244 << 7u);
                uint v10659 = (2147483520u & v10658);
                uint v10660 = (4294967168u & v10659);
                uint v10661 = (127u & v10657);
                v10662 = (v10660 | v10661);
                v10665 = v10316;
                v10666 = v10637;
                v10667 = v10645;
                v10668 = v10639;
                v10669 = v10649;
                v10670 = v10662;
                v10671 = v10641;
                v10672 = v10652;
                v10673 = v10351;
                v10674 = v10246;
                v10675 = v10173;
                v10676 = 0u;
                v10677 = v10351;
                _pc = 10664u;
            }
            if (_pc == 10664u) {
                v10679 = v10665;
                v10680 = v10666;
                v10681 = v10667;
                v10682 = v10668;
                v10683 = v10669;
                v10684 = v10670;
                v10685 = v10671;
                v10686 = v10672;
                v10687 = v10673;
                v10688 = v10674;
                v10689 = v10676;
                v10690 = v10677;
                v10691 = v10675;
                _pc = 10678u;
            }
            if (_pc == 10678u) {
                bool v10692 = (4u > v10691);
                if (v10692) {
                    _pc = 10694u;
                } else {
                    v10762 = v9305;
                    v10763 = v9306;
                    v10764 = v9309;
                    v10765 = v10690;
                    _pc = 10761u;
                }
            }
            if (_pc == 10694u) {
                bool v10695 = (0u == v10691);
                float v10696 = asfloat(v10170);
                v10697 = (1.0f / v10696);
                v10698 = asuint(v10697);
                uint v10699 = (v10243 >> 7u);
                uint v10700 = uint(int(v10684) >> int(2u));
                uint v10701 = (v10700 & 3u);
                uint v10702 = (v10701 << 30u);
                uint v10703 = uint(int(v10702) >> int(30u));
                uint v10704 = (v10695 ? 1u : 0u);
                uint v10705 = uint(int(v10170) >> int(16u));
                uint v10706 = (v10705 << 8u);
                uint v10707 = uint(int(v10706) >> int(8u));
                uint v10708 = (v10703 << 8u);
                uint v10709 = uint(int(v10708) >> int(8u));
                uint v10710 = (v10707 * v10709);
                uint v10711 = (v10704 & v10699);
                float v10712 = asfloat(v10169);
                v10713 = (v10697 * v10712);
                v10718 = asuint(v10713);
                bool v10719 = (int(0u) > int(v10710));
                bool v10720 = (0u != v10711);
                bool v10721 = (0.0f > v10713);
                uint v10722 = (v10720 ? 1u : 4294967295u);
                bool v10723 = (v10713 >= v9619);
                v10724 = (v10722 | v10690);
                bool v10725 = (v10721 || v10723);
                bool v10726 = (v10719 || v10725);
                if (v10726) {
                    v10762 = v9305;
                    v10763 = v9306;
                    v10764 = v9309;
                    v10765 = v10724;
                    _pc = 10761u;
                } else {
                    _pc = 10727u;
                }
            }
            if (_pc == 10727u) {
                uint v10728 = (v10684 >> 4u);
                uint v10729 = (v10728 & 3u);
                uint v10730 = (v10243 & 1u);
                uint v10731 = (v10730 | v10729);
                bool v10732 = (1u != v10731);
                uint v10733 = (v10732 ? 254u : v10236);
                bool v10734 = (0.0f < v10697);
                uint v10735 = (v10684 >> 1u);
                uint v10736 = (v10735 & 1u);
                uint v10737 = (v10732 ? v10736 : v10731);
                bool v10738 = (v10732 && v10734);
                uint v10739 = (v10738 ? v10733 : 255u);
                uint v10740 = (v10732 ? v10739 : v10698);
                float v10741 = asfloat(v9306);
                float v10742 = min(v10741, v10713);
                uint v10748 = asuint(v10742);
                uint v10749 = (v10732 ? v10748 : v10236);
                uint v10750 = (v10737 ^ v10740);
                uint v10751 = (v10732 ? v10750 : v10698);
                bool v10752 = (254u == v10751);
                bool v10753 = (v10732 && v10752);
                uint v10754 = (v10753 ? v10749 : v9306);
                v10755 = (v10732 ? v10754 : v9306);
                uint v10756 = (v10753 ? v9309 : v10236);
                v10757 = (v10732 ? v10756 : v10236);
                uint v10758 = (v10753 ? v9305 : v10718);
                v10759 = (v10732 ? v10758 : v10718);
                v10762 = v10759;
                v10763 = v10755;
                v10764 = v10757;
                v10765 = v10724;
                _pc = 10761u;
            }
            if (_pc == 10761u) {
                uint v10766 = (14u & v10691);
                bool v10767 = (4u == v10766);
                if (v10767) {
                    _pc = 10769u;
                } else {
                    v10844 = v10687;
                    v10845 = v10765;
                    v10846 = 4294967295u;
                    v10847 = 4294967295u;
                    v10848 = 4294967295u;
                    v10849 = v10169;
                    _pc = 10843u;
                }
            }
            if (_pc == 10769u) {
                uint v10770 = (v10170 & 4u);
                uint v10771 = (v10770 | 1u);
                uint v10772 = (v10171 & 4u);
                uint v10773 = (v10772 | 2u);
                uint v10774 = (v10172 << 29u);
                uint v10775 = (v10169 << 29u);
                uint v10776 = (v10771 << 29u);
                uint v10777 = (v10776 | v10170);
                uint v10778 = (v10773 << 29u);
                uint v10779 = (v10778 | v10171);
                uint v10780 = (v10172 | v10774);
                uint v10781 = (v10780 | 1610612736u);
                uint v10782 = (v10775 & 2147483648u);
                uint v10783 = (v10782 | v10169);
                bool v10784 = (v10777 < v10779);
                uint v10785 = (v10784 ? v10777 : v10779);
                bool v10786 = (v10785 < v10781);
                uint v10787 = (v10786 ? v10785 : v10781);
                bool v10788 = (v10777 > v10779);
                uint v10789 = (v10788 ? v10777 : v10779);
                bool v10790 = (v10789 < v10781);
                uint v10791 = (v10790 ? v10789 : v10781);
                bool v10792 = (v10785 > v10791);
                v10793 = (v10792 ? v10785 : v10791);
                bool v10794 = (v10789 > v10781);
                v10795 = (v10794 ? v10789 : v10781);
                bool v10796 = (v10783 < v10787);
                v10797 = (v10796 ? v10783 : v10787);
                bool v10798 = (v10783 > v10787);
                v10799 = (v10798 ? v10783 : v10787);
                bool v10800 = (v10687 != v10765);
                if (v10800) {
                    _pc = 10802u;
                } else {
                    v10834 = v10797;
                    v10835 = v10795;
                    v10836 = v10793;
                    v10837 = v10799;
                    _pc = 10833u;
                }
            }
            if (_pc == 10802u) {
                bool v10803 = (v10799 < v10793);
                uint v10804 = (v10803 ? v10799 : v10793);
                bool v10805 = (v10799 > v10793);
                uint v10806 = (v10805 ? v10799 : v10793);
                bool v10807 = (v10806 < v10795);
                uint v10808 = (v10807 ? v10806 : v10795);
                bool v10809 = (v10804 > v10808);
                uint v10810 = (v10809 ? v10804 : v10808);
                bool v10811 = (v10804 < v10795);
                uint v10812 = (v10811 ? v10804 : v10795);
                bool v10813 = (v10806 > v10795);
                uint v10814 = (v10813 ? v10806 : v10795);
                uint v10815 = (v10797 & 536870911u);
                uint v10816 = (v10815 << 3u);
                uint v10817 = uint(int(v10816) >> int(3u));
                uint v10818 = (v10810 & 536870911u);
                uint v10819 = (v10818 << 3u);
                uint v10820 = uint(int(v10819) >> int(3u));
                uint v10821 = (v10812 & 536870911u);
                uint v10822 = (v10821 << 3u);
                uint v10823 = uint(int(v10822) >> int(3u));
                bool v10824 = (v10820 == v10687);
                bool v10825 = (v10823 == v10687);
                uint v10826 = (v10824 ? v10814 : 4294967295u);
                bool v10827 = (v10817 == v10687);
                uint v10828 = (v10825 ? v10810 : v10826);
                v10829 = (v10827 ? v10810 : 4294967295u);
                bool v10830 = (v10825 || v10827);
                v10831 = (v10830 ? v10814 : 4294967295u);
                v10832 = (v10827 ? v10812 : v10828);
                v10834 = v10832;
                v10835 = 4294967295u;
                v10836 = v10829;
                v10837 = v10831;
                _pc = 10833u;
            }
            if (_pc == 10833u) {
                uint v10838 = (v10834 & 536870911u);
                uint v10839 = (v10838 << 3u);
                v10840 = uint(int(v10839) >> int(3u));
                bool v10841 = (int(4294967295u) > int(v10834));
                v10842 = (v10841 ? v10840 : v10765);
                v10844 = v10842;
                v10845 = v10840;
                v10846 = v10835;
                v10847 = v10836;
                v10848 = v10837;
                v10849 = v10840;
                _pc = 10843u;
            }
            if (_pc == 10843u) {
                v10851 = v10762;
                v10852 = v10763;
                v10853 = v10236;
                v10854 = v10237;
                v10855 = v10764;
                v10856 = v10679;
                v10857 = v10680;
                v10858 = v10681;
                v10859 = v10682;
                v10860 = v10683;
                v10861 = v10684;
                v10862 = v10685;
                v10863 = v10243;
                v10864 = v10244;
                v10865 = v10245;
                v10866 = v10246;
                v10867 = v10686;
                v10868 = v10844;
                v10869 = v10688;
                v10870 = 3u;
                v10871 = v10689;
                v10872 = v10845;
                v10873 = v10846;
                v10874 = v10847;
                v10875 = v10848;
                v10876 = v10849;
                _pc = 10850u;
            }
            if (_pc == 10850u) {
                bool v10877 = (3u != v10870);
                if (v10877) {
                    _pc = 10881u; break;
                } else {
                    _pc = 10878u;
                }
            }
            if (_pc == 10878u) {
                v10879 = (v9303 + 1u);
                bool v10880 = (v10879 < 4096u);
                if (v10880) {
                    v9303 = v10879;
                    v9304 = v9582;
                    v9305 = v10851;
                    v9306 = v10852;
                    v9307 = v10853;
                    v9308 = v10854;
                    v9309 = v10855;
                    v9310 = v10856;
                    v9311 = v10857;
                    v9312 = v10858;
                    v9313 = v10859;
                    v9314 = v10860;
                    v9315 = v10861;
                    v9316 = v10862;
                    v9317 = v10863;
                    v9318 = v10864;
                    v9319 = v10865;
                    v9320 = v10866;
                    v9321 = v10867;
                    v9322 = v10868;
                    v9323 = v10869;
                    v9324 = v10871;
                    v9325 = v10872;
                    v9326 = v10873;
                    v9327 = v10874;
                    v9328 = v10875;
                    v9329 = v10876;
                    _pc = 9302u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
    if (_pc == 10881u) {
        v10882 = (0u != v10855);
        v10883 = (4294967295u == v9590);
        bool v10884 = (v10883 != true);
        bool v10885 = (v10882 ? false : v10884);
        if (v10885) {
            v10916 = 0u;
            _pc = 10915u;
        } else {
            _pc = 10886u;
        }
    }
    if (_pc == 10886u) {
        v10890 = asfloat(v7507);
        float v10891 = (v10889 + v10890);
        float v10892 = (v10890 - v10889);
        v10893 = asfloat(v10852);
        v10894 = (v10891 > v10893);
        v10895 = asfloat(v10851);
        v10896 = (v10892 < v10895);
        bool v10897 = (v10894 && v10896);
        bool v10898 = (v10883 ? v10897 : true);
        bool v10899 = (v10882 ? v10897 : v10898);
        if (v10899) {
            v10916 = 4294967295u;
            _pc = 10915u;
        } else {
            _pc = 10900u;
        }
    }
    if (_pc == 10900u) {
        float v10904 = (v10890 - v10903);
        bool v10905 = (v10895 < v10893);
        bool v10906 = (v10895 >= v10904);
        bool v10907 = (v10905 && v10906);
        bool v10908 = (v10896 ? false : v10907);
        bool v10909 = (v10894 ? v10908 : v10907);
        bool v10910 = (v10883 && v10909);
        bool v10911 = (v10882 ? v10909 : v10910);
        v10912 = (v10911 ? 4294967295u : 0u);
        v10916 = v10912;
        _pc = 10915u;
    }
    if (_pc == 10915u) {
        bool v10917 = (4294967295u == v10916);
        v10918 = (v10917 ? 1u : 0u);
        v10921 = v9250;
        v10922 = v10918;
        _pc = 10920u;
    }
    if (_pc == 10920u) {
        if (v7524) {
            _pc = 10924u;
        } else {
            v11781 = v81;
            v11782 = v7500;
            v11783 = v10921;
            v11784 = v7501;
            v11785 = v7502;
            v11786 = v7503;
            v11787 = v7504;
            v11788 = v7505;
            v11789 = v7506;
            v11790 = v7507;
            v11791 = v7508;
            v11792 = v7509;
            v11793 = v7511;
            v11794 = v10922;
            v11795 = v9231;
            v11796 = 0u;
            _pc = 11780u;
        }
    }
    if (_pc == 10924u) {
        v10935 = asfloat(v7507);
        v10936 = mad(v10935, v233, v366);
        v10937 = mad(v10935, v245, v369);
        v10938 = mad(v10935, v253, v372);
        v10939 = mad(asfloat(0xbe800000u), v233, v10936);
        v10940 = mad(asfloat(0xbe800000u), v245, v10937);
        v10941 = mad(asfloat(0xbe800000u), v253, v10938);
        float v10942 = mad(v10932, v10940, v10928);
        v10943 = asuint(v10942);
        float v10944 = mad(v10934, v10941, v10930);
        v10945 = asuint(v10944);
        float v10946 = mad(v10932, v10939, v10926);
        v10947 = asuint(v10946);
        v10949 = 0u;
        v10950 = 0u;
        v10951 = v10945;
        v10952 = v10943;
        v10953 = v10947;
        _pc = 10948u;
    }
    if (_pc == 10948u) {
        while (true) {
            v10954 = asfloat(v10953);
            float v10955 = abs(v10954);
            bool v10956 = (v10955 >= 1.0f);
            v10957 = asfloat(v10952);
            float v10958 = abs(v10957);
            bool v10959 = (v10958 >= 1.0f);
            v10960 = asfloat(v10951);
            float v10961 = abs(v10960);
            bool v10962 = (v10961 >= 1.0f);
            v10963 = (2147483647u & v10953);
            v10964 = (2147483647u & v10952);
            v10965 = (2147483647u & v10951);
            bool v10966 = (v10962 != true);
            bool v10967 = (v10959 ? false : v10966);
            bool v10968 = (v10956 ? false : v10967);
            if (v10968) {
                v10978 = 0u;
                _pc = 10977u;
            } else {
                _pc = 10969u;
            }
            if (_pc == 10969u) {
                bool v10974 = (v10973 > v10950);
                v10975 = (v10974 ? 4294967295u : 0u);
                v10978 = v10975;
                _pc = 10977u;
            }
            if (_pc == 10977u) {
                bool v10979 = (4294967295u == v10978);
                if (v10979) {
                    _pc = 11726u;
                } else {
                    _pc = 10980u; break;
                }
            }
            if (_pc == 11726u) {
                v11727 = (v10950 + 1u);
                uint v11728 = (v11727 << 4u);
                uint v11730 = (v11728 + 1680u);
                float4 v11731 = asfloat(heap_bab(v357).Load4((v11728 + 1588u)));
                float v11732 = v11731.x;
                float v11735 = v11731.y;
                float v11738 = v11731.z;
                float v11741 = v11731.w;
                float4 v11742 = float4(asfloat(heap_bab(v357).Load(v11730)), 0.0f, 0.0f, 0.0f);
                float v11743 = v11742.x;
                float v11744 = mad(v11741, v10939, v11732);
                v11745 = asuint(v11744);
                float v11746 = mad(v11741, v10940, v11735);
                v11747 = asuint(v11746);
                float v11748 = mad(v11743, v10941, v11738);
                v11749 = asuint(v11748);
                v11750 = (v10949 + 1u);
                bool v11751 = (v11750 < 4096u);
                if (v11751) {
                    v10949 = v11750;
                    v10950 = v11727;
                    v10951 = v11749;
                    v10952 = v11747;
                    v10953 = v11745;
                    _pc = 10948u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
    if (_pc == 10980u) {
        float v10981 = asfloat(v10963);
        bool v10982 = (1.0f < v10981);
        float v10983 = asfloat(v10964);
        bool v10984 = (1.0f < v10983);
        float v10985 = asfloat(v10965);
        bool v10986 = (1.0f < v10985);
        bool v10987 = (v10984 || v10986);
        bool v10988 = (v10982 || v10987);
        if (v10988) {
            _pc = 11330u;
        } else {
            _pc = 10989u;
        }
    }
    if (_pc == 10989u) {
        float v10996 = mad(v10960, 0.5f, 0.5f);
        float v10997 = mad(v10954, 0.5f, 0.5f);
        float v11000 = mad(v10998, v10996, asfloat(0xbf000000u));
        v11001 = (v10998 * v10996);
        float v11006 = mad(v10957, 0.5f, 0.5f);
        float v11007 = mad(v10999, v10997, asfloat(0xbf000000u));
        v11008 = uint(int(v11000));
        float v11009 = mad(v10999, v11006, asfloat(0xbf000000u));
        v11010 = (v10999 * v11006);
        v11015 = uint(int(v11007));
        v11016 = (v10999 * v10997);
        v11020 = uint(int(v11009));
        v11022 = 0u;
        v11023 = 0u;
        v11024 = 4294967295u;
        v11025 = 4294967295u;
        v11026 = 4294967295u;
        v11027 = 0u;
        _pc = 11021u;
    }
    if (_pc == 11021u) {
        while (true) {
            uint v11028 = (v11023 >> 2u);
            v11029 = (v10992 <= v11020);
            v11030 = (v11028 + v11015);
            v11031 = (v10995 <= v11008);
            v11032 = (v10992 <= v11030);
            bool v11033 = (v11031 || v11032);
            bool v11034 = (v11029 || v11033);
            if (v11034) {
                v11095 = v11024;
                v11096 = v11025;
                v11097 = v11026;
                v11098 = v11027;
                _pc = 11094u;
            } else {
                _pc = 11035u;
            }
            if (_pc == 11035u) {
                uint v11036 = (v11008 | v11030);
                uint v11037 = (v11036 | v11020);
                bool v11038 = (int(4294967295u) < int(v11037));
                if (v11038) {
                    _pc = 11040u;
                } else {
                    v11095 = v11024;
                    v11096 = v11025;
                    v11097 = v11026;
                    v11098 = v11027;
                    _pc = 11094u;
                }
            }
            if (_pc == 11040u) {
                float v11041 = float(int(v11020));
                float v11042 = (0.5f - v11010);
                float v11043 = float(int(v11030));
                float v11044 = (0.5f - v11016);
                float v11045 = (0.5f - v11001);
                float v11046 = (v11042 + v11041);
                float v11047 = float(int(v11008));
                float v11048 = (v11044 + v11043);
                float v11049 = (v11046 * v11046);
                float v11052 = (v11045 + v11047);
                float v11053 = mad(v11048, v11048, v11049);
                float v11054 = mad(v11052, v11052, v11053);
                float v11055 = rsqrt(v11054);
                float v11056 = (v11055 * v11046);
                float v11060 = (v11055 * v11048);
                float v11064 = (v11055 * v11052);
                float v11068 = (asfloat(0x80000000u) - v245);
                float v11069 = (v11068 * v11056);
                float v11074 = (asfloat(0x80000000u) - v233);
                float v11075 = mad(v11074, v11060, v11069);
                float v11076 = (asfloat(0x80000000u) - v253);
                float v11077 = mad(v11064, v11076, v11075);
                float v11078 = saturate(v11077);
                float v11080 = asfloat(v11027);
                bool v11081 = (v11078 > v11080);
                float v11082 = max(v11078, v11080);
                v11089 = asuint(v11082);
                v11090 = (v11081 ? v11030 : v11026);
                v11091 = (v11081 ? v11020 : v11025);
                v11092 = (v11081 ? v11008 : v11024);
                v11095 = v11092;
                v11096 = v11091;
                v11097 = v11090;
                v11098 = v11089;
                _pc = 11094u;
            }
            if (_pc == 11094u) {
                v11099 = (1u + v11008);
                v11100 = (v10995 <= v11099);
                bool v11101 = (v11032 || v11100);
                bool v11102 = (v11029 || v11101);
                if (v11102) {
                    v11163 = v11095;
                    v11164 = v11096;
                    v11165 = v11097;
                    v11166 = v11098;
                    _pc = 11162u;
                } else {
                    _pc = 11103u;
                }
            }
            if (_pc == 11103u) {
                uint v11104 = (v11099 | v11030);
                uint v11105 = (v11104 | v11020);
                bool v11106 = (int(4294967295u) < int(v11105));
                if (v11106) {
                    _pc = 11108u;
                } else {
                    v11163 = v11095;
                    v11164 = v11096;
                    v11165 = v11097;
                    v11166 = v11098;
                    _pc = 11162u;
                }
            }
            if (_pc == 11108u) {
                float v11109 = float(int(v11020));
                float v11110 = (0.5f - v11010);
                float v11111 = float(int(v11030));
                float v11112 = (0.5f - v11016);
                float v11113 = (0.5f - v11001);
                float v11114 = (v11110 + v11109);
                float v11115 = float(int(v11099));
                float v11116 = (v11112 + v11111);
                float v11117 = (v11114 * v11114);
                float v11120 = (v11113 + v11115);
                float v11121 = mad(v11116, v11116, v11117);
                float v11122 = mad(v11120, v11120, v11121);
                float v11123 = rsqrt(v11122);
                float v11124 = (v11123 * v11114);
                float v11128 = (v11123 * v11116);
                float v11132 = (v11123 * v11120);
                float v11136 = (asfloat(0x80000000u) - v245);
                float v11137 = (v11136 * v11124);
                float v11142 = (asfloat(0x80000000u) - v233);
                float v11143 = mad(v11142, v11128, v11137);
                float v11144 = (asfloat(0x80000000u) - v253);
                float v11145 = mad(v11132, v11144, v11143);
                float v11146 = saturate(v11145);
                float v11148 = asfloat(v11098);
                bool v11149 = (v11146 > v11148);
                float v11150 = max(v11146, v11148);
                v11157 = asuint(v11150);
                v11158 = (v11149 ? v11030 : v11097);
                v11159 = (v11149 ? v11020 : v11096);
                v11160 = (v11149 ? v11099 : v11095);
                v11163 = v11160;
                v11164 = v11159;
                v11165 = v11158;
                v11166 = v11157;
                _pc = 11162u;
            }
            if (_pc == 11162u) {
                v11167 = (1u + v11020);
                v11168 = (v11023 + 1u);
                v11169 = (v10992 <= v11167);
                bool v11170 = (v11032 || v11169);
                bool v11171 = (v11031 || v11170);
                if (v11171) {
                    v11232 = v11163;
                    v11233 = v11164;
                    v11234 = v11165;
                    v11235 = v11166;
                    _pc = 11231u;
                } else {
                    _pc = 11172u;
                }
            }
            if (_pc == 11172u) {
                uint v11173 = (v11008 | v11030);
                uint v11174 = (v11173 | v11167);
                bool v11175 = (int(4294967295u) < int(v11174));
                if (v11175) {
                    _pc = 11177u;
                } else {
                    v11232 = v11163;
                    v11233 = v11164;
                    v11234 = v11165;
                    v11235 = v11166;
                    _pc = 11231u;
                }
            }
            if (_pc == 11177u) {
                float v11178 = float(int(v11167));
                float v11179 = (0.5f - v11010);
                float v11180 = float(int(v11030));
                float v11181 = (0.5f - v11016);
                float v11182 = (0.5f - v11001);
                float v11183 = (v11179 + v11178);
                float v11184 = float(int(v11008));
                float v11185 = (v11181 + v11180);
                float v11186 = (v11183 * v11183);
                float v11189 = (v11182 + v11184);
                float v11190 = mad(v11185, v11185, v11186);
                float v11191 = mad(v11189, v11189, v11190);
                float v11192 = rsqrt(v11191);
                float v11193 = (v11192 * v11183);
                float v11197 = (v11192 * v11185);
                float v11201 = (v11192 * v11189);
                float v11205 = (asfloat(0x80000000u) - v245);
                float v11206 = (v11205 * v11193);
                float v11211 = (asfloat(0x80000000u) - v233);
                float v11212 = mad(v11211, v11197, v11206);
                float v11213 = (asfloat(0x80000000u) - v253);
                float v11214 = mad(v11201, v11213, v11212);
                float v11215 = saturate(v11214);
                float v11217 = asfloat(v11166);
                bool v11218 = (v11215 > v11217);
                float v11219 = max(v11215, v11217);
                v11226 = asuint(v11219);
                v11227 = (v11218 ? v11030 : v11165);
                v11228 = (v11218 ? v11167 : v11164);
                v11229 = (v11218 ? v11008 : v11163);
                v11232 = v11229;
                v11233 = v11228;
                v11234 = v11227;
                v11235 = v11226;
                _pc = 11231u;
            }
            if (_pc == 11231u) {
                v11236 = (v11168 + 1u);
                bool v11237 = (v11100 || v11169);
                bool v11238 = (v11032 || v11237);
                if (v11238) {
                    v11299 = v11232;
                    v11300 = v11233;
                    v11301 = v11234;
                    v11302 = v11235;
                    _pc = 11298u;
                } else {
                    _pc = 11239u;
                }
            }
            if (_pc == 11239u) {
                uint v11240 = (v11099 | v11030);
                uint v11241 = (v11240 | v11167);
                bool v11242 = (int(4294967295u) < int(v11241));
                if (v11242) {
                    _pc = 11244u;
                } else {
                    v11299 = v11232;
                    v11300 = v11233;
                    v11301 = v11234;
                    v11302 = v11235;
                    _pc = 11298u;
                }
            }
            if (_pc == 11244u) {
                float v11245 = float(int(v11167));
                float v11246 = (0.5f - v11010);
                float v11247 = float(int(v11030));
                float v11248 = (0.5f - v11016);
                float v11249 = (0.5f - v11001);
                float v11250 = (v11246 + v11245);
                float v11251 = float(int(v11099));
                float v11252 = (v11248 + v11247);
                float v11253 = (v11250 * v11250);
                float v11256 = (v11249 + v11251);
                float v11257 = mad(v11252, v11252, v11253);
                float v11258 = mad(v11256, v11256, v11257);
                float v11259 = rsqrt(v11258);
                float v11260 = (v11259 * v11250);
                float v11264 = (v11259 * v11252);
                float v11268 = (v11259 * v11256);
                float v11272 = (asfloat(0x80000000u) - v245);
                float v11273 = (v11272 * v11260);
                float v11278 = (asfloat(0x80000000u) - v233);
                float v11279 = mad(v11278, v11264, v11273);
                float v11280 = (asfloat(0x80000000u) - v253);
                float v11281 = mad(v11268, v11280, v11279);
                float v11282 = saturate(v11281);
                float v11284 = asfloat(v11235);
                bool v11285 = (v11282 > v11284);
                float v11286 = max(v11282, v11284);
                v11293 = asuint(v11286);
                v11294 = (v11285 ? v11030 : v11234);
                v11295 = (v11285 ? v11167 : v11233);
                v11296 = (v11285 ? v11099 : v11232);
                v11299 = v11296;
                v11300 = v11295;
                v11301 = v11294;
                v11302 = v11293;
                _pc = 11298u;
            }
            if (_pc == 11298u) {
                uint v11303 = (v11236 + 1u);
                v11304 = (v11303 + 1u);
                bool v11305 = (v11304 == 8u);
                v11306 = (v11022 + 1u);
                bool v11307 = (v11306 >= 4096u);
                bool v11308 = (v11305 || v11307);
                if (v11308) {
                    _pc = 11309u; break;
                } else {
                    v11022 = v11306;
                    v11023 = v11304;
                    v11024 = v11299;
                    v11025 = v11300;
                    v11026 = v11301;
                    v11027 = v11302;
                    _pc = 11021u; continue;
                }
            }
            break;
        }
    }
    if (_pc == 11309u) {
        bool v11310 = (4294967295u != v11301);
        if (v11310) {
            _pc = 11312u;
        } else {
            _pc = 11330u;
        }
    }
    if (_pc == 11312u) {
        float v11313 = float(v10950);
        uint v11314 = (v10995 * v11301);
        uint v11320 = (v10995 * v11300);
        uint v11321 = uint(v11313);
        uint v11322 = (v11314 * v10992);
        uint v11323 = (v10992 * v11321);
        uint v11324 = (v11323 * v10992);
        uint v11325 = (v11324 * v10995);
        uint v11326 = (v11299 + v11325);
        uint v11327 = (v11326 + v11320);
        uint v11328 = (v11327 + v11322);
        heap_rwbuf(v11317)[v11328] = float4(asfloat(0x00000040u), asfloat(0x00000040u), asfloat(0x00000040u), asfloat(0x00000040u));
        _pc = 11330u;
    }
    if (_pc == 11330u) {
        float v11333 = (v10935 + v303);
        v11334 = asuint(v11333);
        bool v11335 = (asfloat(0x42000000u) > v80);
        bool v11337 = (v11336 >= v11333);
        bool v11338 = (v11337 != true);
        bool v11339 = (v11335 ? v11338 : true);
        if (v11339) {
            v11725 = v81;
            _pc = 11724u;
        } else {
            _pc = 11340u;
        }
    }
    if (_pc == 11340u) {
        float v11351 = mad(v11348, v10936, v11342);
        v11352 = asuint(v11351);
        float v11353 = mad(v11350, v10938, v11346);
        v11354 = asuint(v11353);
        float v11355 = mad(v11348, v10937, v11344);
        v11356 = asuint(v11355);
        v11358 = 0u;
        v11359 = 0u;
        v11360 = v11354;
        v11361 = v11356;
        v11362 = v11352;
        _pc = 11357u;
    }
    if (_pc == 11357u) {
        while (true) {
            v11363 = asfloat(v11362);
            float v11364 = abs(v11363);
            bool v11365 = (v11364 > 1.0f);
            v11366 = asfloat(v11361);
            float v11367 = abs(v11366);
            bool v11368 = (v11367 > 1.0f);
            v11369 = asfloat(v11360);
            float v11370 = abs(v11369);
            bool v11371 = (v11370 > 1.0f);
            bool v11372 = (v11368 || v11371);
            bool v11373 = (v11365 || v11372);
            v11374 = (v11373 ? 4294967295u : 0u);
            bool v11375 = (v11371 != true);
            bool v11376 = (v11368 ? false : v11375);
            bool v11377 = (v11365 ? false : v11376);
            if (v11377) {
                v11387 = 0u;
                _pc = 11386u;
            } else {
                _pc = 11378u;
            }
            if (_pc == 11378u) {
                bool v11383 = (v11382 > v11359);
                v11384 = (v11383 ? 4294967295u : 0u);
                v11387 = v11384;
                _pc = 11386u;
            }
            if (_pc == 11386u) {
                bool v11388 = (4294967295u == v11387);
                if (v11388) {
                    _pc = 11697u;
                } else {
                    _pc = 11389u; break;
                }
            }
            if (_pc == 11697u) {
                v11698 = (v11359 + 1u);
                uint v11699 = (v11698 << 4u);
                uint v11701 = (v11699 + 1292u);
                float4 v11702 = asfloat(heap_bab(v357).Load4((v11699 + 1200u)));
                float v11703 = v11702.x;
                float v11706 = v11702.y;
                float v11709 = v11702.z;
                float v11712 = v11702.w;
                float4 v11713 = float4(asfloat(heap_bab(v357).Load(v11701)), 0.0f, 0.0f, 0.0f);
                float v11714 = v11713.x;
                float v11715 = mad(v11712, v10936, v11703);
                v11716 = asuint(v11715);
                float v11717 = mad(v11712, v10937, v11706);
                v11718 = asuint(v11717);
                float v11719 = mad(v11714, v10938, v11709);
                v11720 = asuint(v11719);
                v11721 = (v11358 + 1u);
                bool v11722 = (v11721 < 4096u);
                if (v11722) {
                    v11358 = v11721;
                    v11359 = v11698;
                    v11360 = v11720;
                    v11361 = v11718;
                    v11362 = v11716;
                    _pc = 11357u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
    if (_pc == 11389u) {
        bool v11390 = (4294967295u == v11374);
        if (v11390) {
            v11725 = v11360;
            _pc = 11724u;
        } else {
            _pc = 11391u;
        }
    }
    if (_pc == 11391u) {
        float v11404 = float(v11359);
        float v11405 = mad(v11369, 0.5f, 0.5f);
        float v11406 = mad(v11366, 0.5f, 0.5f);
        float v11407 = mad(v11363, 0.5f, 0.5f);
        v11408 = uint(v11404);
        float v11411 = mad(v11409, v11405, asfloat(0xbf000000u));
        float v11412 = mad(v11410, v11407, asfloat(0xbf000000u));
        v11413 = (v11409 * v11405);
        float v11418 = mad(v11410, v11406, asfloat(0xbf000000u));
        v11419 = (v11410 * v11406);
        v11424 = uint(int(v11411));
        v11425 = uint(int(v11412));
        v11426 = (v11410 * v11407);
        v11430 = uint(int(v11418));
        v11432 = 0u;
        v11433 = 0u;
        _pc = 11431u;
    }
    if (_pc == 11431u) {
        while (true) {
            uint v11434 = (v11433 >> 2u);
            v11435 = (v11394 <= v11430);
            v11436 = (v11434 + v11425);
            v11437 = (v11397 <= v11424);
            v11438 = (v11394 <= v11436);
            bool v11439 = (v11437 || v11438);
            bool v11440 = (v11435 || v11439);
            if (v11440) {
                _pc = 11499u;
            } else {
                _pc = 11441u;
            }
            if (_pc == 11441u) {
                uint v11442 = (v11424 | v11436);
                uint v11443 = (v11442 | v11430);
                bool v11444 = (int(4294967295u) < int(v11443));
                if (v11444) {
                    _pc = 11446u;
                } else {
                    _pc = 11499u;
                }
            }
            if (_pc == 11446u) {
                float v11447 = float(int(v11430));
                float v11448 = (0.5f - v11419);
                float v11449 = float(int(v11436));
                float v11450 = (0.5f - v11426);
                float v11451 = (v11448 + v11447);
                float v11452 = float(int(v11424));
                float v11453 = (v11450 + v11449);
                float v11454 = (0.5f - v11413);
                float v11455 = (v11451 * v11451);
                float v11458 = (v11454 + v11452);
                float v11459 = mad(v11453, v11453, v11455);
                float v11460 = mad(v11458, v11458, v11459);
                float v11461 = rsqrt(v11460);
                float v11462 = (v11461 * v11451);
                float v11466 = (v11461 * v11453);
                float v11470 = (v11461 * v11458);
                float v11474 = (asfloat(0x80000000u) - v245);
                float v11475 = (v11474 * v11462);
                float v11480 = (asfloat(0x80000000u) - v233);
                float v11481 = mad(v11480, v11466, v11475);
                float v11482 = (asfloat(0x80000000u) - v253);
                float v11483 = mad(v11470, v11482, v11481);
                float v11484 = saturate(v11483);
                bool v11485 = (0.0f < v11484);
                if (v11485) {
                    _pc = 11487u;
                } else {
                    _pc = 11499u;
                }
            }
            if (_pc == 11487u) {
                uint v11488 = (v11394 * v11408);
                uint v11489 = (v11397 * v11436);
                uint v11490 = (v11397 * v11430);
                uint v11491 = (v11488 * v11394);
                uint v11492 = (v11489 * v11394);
                uint v11493 = (v11491 * v11397);
                uint v11494 = (v11424 + v11493);
                uint v11495 = (v11494 + v11490);
                uint v11496 = (v11495 + v11492);
                heap_rwbuf(v11400)[v11496] = float4(v11497, v11497, v11497, v11497);
                _pc = 11499u;
            }
            if (_pc == 11499u) {
                v11500 = (1u + v11424);
                v11501 = (v11397 <= v11500);
                bool v11502 = (v11438 || v11501);
                bool v11503 = (v11435 || v11502);
                if (v11503) {
                    _pc = 11562u;
                } else {
                    _pc = 11504u;
                }
            }
            if (_pc == 11504u) {
                uint v11505 = (v11500 | v11436);
                uint v11506 = (v11505 | v11430);
                bool v11507 = (int(4294967295u) < int(v11506));
                if (v11507) {
                    _pc = 11509u;
                } else {
                    _pc = 11562u;
                }
            }
            if (_pc == 11509u) {
                float v11510 = float(int(v11430));
                float v11511 = (0.5f - v11419);
                float v11512 = float(int(v11436));
                float v11513 = (0.5f - v11426);
                float v11514 = (v11511 + v11510);
                float v11515 = float(int(v11500));
                float v11516 = (v11513 + v11512);
                float v11517 = (0.5f - v11413);
                float v11518 = (v11514 * v11514);
                float v11521 = (v11517 + v11515);
                float v11522 = mad(v11516, v11516, v11518);
                float v11523 = mad(v11521, v11521, v11522);
                float v11524 = rsqrt(v11523);
                float v11525 = (v11524 * v11514);
                float v11529 = (v11524 * v11516);
                float v11533 = (v11524 * v11521);
                float v11537 = (asfloat(0x80000000u) - v245);
                float v11538 = (v11537 * v11525);
                float v11543 = (asfloat(0x80000000u) - v233);
                float v11544 = mad(v11543, v11529, v11538);
                float v11545 = (asfloat(0x80000000u) - v253);
                float v11546 = mad(v11533, v11545, v11544);
                float v11547 = saturate(v11546);
                bool v11548 = (0.0f < v11547);
                if (v11548) {
                    _pc = 11550u;
                } else {
                    _pc = 11562u;
                }
            }
            if (_pc == 11550u) {
                uint v11551 = (v11394 * v11408);
                uint v11552 = (v11397 * v11436);
                uint v11553 = (v11397 * v11430);
                uint v11554 = (v11551 * v11394);
                uint v11555 = (v11552 * v11394);
                uint v11556 = (v11554 * v11397);
                uint v11557 = (v11500 + v11556);
                uint v11558 = (v11557 + v11553);
                uint v11559 = (v11558 + v11555);
                heap_rwbuf(v11400)[v11559] = float4(v11560, v11560, v11560, v11560);
                _pc = 11562u;
            }
            if (_pc == 11562u) {
                v11563 = (1u + v11430);
                v11564 = (v11433 + 1u);
                v11565 = (v11394 <= v11563);
                bool v11566 = (v11438 || v11565);
                bool v11567 = (v11437 || v11566);
                if (v11567) {
                    _pc = 11626u;
                } else {
                    _pc = 11568u;
                }
            }
            if (_pc == 11568u) {
                uint v11569 = (v11424 | v11436);
                uint v11570 = (v11569 | v11563);
                bool v11571 = (int(4294967295u) < int(v11570));
                if (v11571) {
                    _pc = 11573u;
                } else {
                    _pc = 11626u;
                }
            }
            if (_pc == 11573u) {
                float v11574 = float(int(v11563));
                float v11575 = (0.5f - v11419);
                float v11576 = float(int(v11436));
                float v11577 = (0.5f - v11426);
                float v11578 = (v11575 + v11574);
                float v11579 = float(int(v11424));
                float v11580 = (v11577 + v11576);
                float v11581 = (0.5f - v11413);
                float v11582 = (v11578 * v11578);
                float v11585 = (v11581 + v11579);
                float v11586 = mad(v11580, v11580, v11582);
                float v11587 = mad(v11585, v11585, v11586);
                float v11588 = rsqrt(v11587);
                float v11589 = (v11588 * v11578);
                float v11593 = (v11588 * v11580);
                float v11597 = (v11588 * v11585);
                float v11601 = (asfloat(0x80000000u) - v245);
                float v11602 = (v11601 * v11589);
                float v11607 = (asfloat(0x80000000u) - v233);
                float v11608 = mad(v11607, v11593, v11602);
                float v11609 = (asfloat(0x80000000u) - v253);
                float v11610 = mad(v11597, v11609, v11608);
                float v11611 = saturate(v11610);
                bool v11612 = (0.0f < v11611);
                if (v11612) {
                    _pc = 11614u;
                } else {
                    _pc = 11626u;
                }
            }
            if (_pc == 11614u) {
                uint v11615 = (v11394 * v11408);
                uint v11616 = (v11397 * v11436);
                uint v11617 = (v11397 * v11563);
                uint v11618 = (v11615 * v11394);
                uint v11619 = (v11616 * v11394);
                uint v11620 = (v11618 * v11397);
                uint v11621 = (v11424 + v11620);
                uint v11622 = (v11621 + v11617);
                uint v11623 = (v11622 + v11619);
                heap_rwbuf(v11400)[v11623] = float4(v11624, v11624, v11624, v11624);
                _pc = 11626u;
            }
            if (_pc == 11626u) {
                v11627 = (v11564 + 1u);
                bool v11628 = (v11501 || v11565);
                bool v11629 = (v11438 || v11628);
                if (v11629) {
                    _pc = 11688u;
                } else {
                    _pc = 11630u;
                }
            }
            if (_pc == 11630u) {
                uint v11631 = (v11500 | v11436);
                uint v11632 = (v11631 | v11563);
                bool v11633 = (int(4294967295u) < int(v11632));
                if (v11633) {
                    _pc = 11635u;
                } else {
                    _pc = 11688u;
                }
            }
            if (_pc == 11635u) {
                float v11636 = float(int(v11563));
                float v11637 = (0.5f - v11419);
                float v11638 = float(int(v11436));
                float v11639 = (0.5f - v11426);
                float v11640 = (v11637 + v11636);
                float v11641 = float(int(v11500));
                float v11642 = (v11639 + v11638);
                float v11643 = (0.5f - v11413);
                float v11644 = (v11640 * v11640);
                float v11647 = (v11643 + v11641);
                float v11648 = mad(v11642, v11642, v11644);
                float v11649 = mad(v11647, v11647, v11648);
                float v11650 = rsqrt(v11649);
                float v11651 = (v11650 * v11640);
                float v11655 = (v11650 * v11642);
                float v11659 = (v11650 * v11647);
                float v11663 = (asfloat(0x80000000u) - v245);
                float v11664 = (v11663 * v11651);
                float v11669 = (asfloat(0x80000000u) - v233);
                float v11670 = mad(v11669, v11655, v11664);
                float v11671 = (asfloat(0x80000000u) - v253);
                float v11672 = mad(v11659, v11671, v11670);
                float v11673 = saturate(v11672);
                bool v11674 = (0.0f < v11673);
                if (v11674) {
                    _pc = 11676u;
                } else {
                    _pc = 11688u;
                }
            }
            if (_pc == 11676u) {
                uint v11677 = (v11394 * v11408);
                uint v11678 = (v11397 * v11436);
                uint v11679 = (v11397 * v11563);
                uint v11680 = (v11677 * v11394);
                uint v11681 = (v11678 * v11394);
                uint v11682 = (v11680 * v11397);
                uint v11683 = (v11500 + v11682);
                uint v11684 = (v11683 + v11679);
                uint v11685 = (v11684 + v11681);
                heap_rwbuf(v11400)[v11685] = float4(v11686, v11686, v11686, v11686);
                _pc = 11688u;
            }
            if (_pc == 11688u) {
                uint v11689 = (v11627 + 1u);
                v11690 = (v11689 + 1u);
                bool v11691 = (v11690 == 8u);
                v11692 = (v11432 + 1u);
                bool v11693 = (v11692 >= 4096u);
                bool v11694 = (v11691 || v11693);
                if (v11694) {
                    v11725 = v11424;
                    _pc = 11724u; break;
                } else {
                    v11432 = v11692;
                    v11433 = v11690;
                    _pc = 11431u; continue;
                }
            }
            break;
        }
    }
    if (_pc == 11724u) {
        v11781 = v11725;
        v11782 = v7500;
        v11783 = v10921;
        v11784 = v7501;
        v11785 = v7502;
        v11786 = v7503;
        v11787 = v7504;
        v11788 = v7505;
        v11789 = v7506;
        v11790 = v11334;
        v11791 = v7508;
        v11792 = v7509;
        v11793 = v7511;
        v11794 = v10922;
        v11795 = v9231;
        v11796 = v7510;
        _pc = 11780u;
    }
    if (_pc == 11780u) {
        bool v11797 = (0u != v11794);
        bool v11798 = (0u != v11791);
        float v11799 = asfloat(v11792);
        float v11800 = (asfloat(0x44ffe000u) * v11799);
        float v11803 = asfloat(v11790);
        uint v11804 = f32tof16(v11803);
        uint v11805 = (v11804 & 65535u);
        uint v11806 = (v11781 & 4294901760u);
        uint v11807 = (v11806 | v11805);
        float v11808 = asfloat(v11787);
        float v11809 = (asfloat(0x44ffe000u) * v11808);
        uint v11812 = (v11797 ? 268435456u : 0u);
        uint v11813 = (v11798 ? 1073741824u : 0u);
        bool v11814 = (0u != v11795);
        bool v11815 = (0u != v11796);
        uint v11816 = (v11793 << 10u);
        uint v11817 = (v11789 << 11u);
        uint v11818 = (v11812 | v11813);
        uint v11819 = (v11814 ? 32768u : 0u);
        uint v11820 = (v11815 ? 2147483648u : 0u);
        bool v11826 = (0u != v11788);
        uint v11827 = uint(v11800);
        uint v11833 = (v11782 << 27u);
        uint v11834 = (v11833 | v11819);
        uint v11835 = (v11786 << 17u);
        uint v11836 = (v11826 ? 536870912u : 0u);
        uint v11837 = (268433408u & v11817);
        uint v11838 = (v11818 | v11820);
        uint v11839 = (v11838 | v11827);
        uint v11840 = (130048u & v11816);
        uint v11841 = uint(v11809);
        uint v11842 = (v11841 << 16u);
        uint v11843 = (32767u & v11807);
        uint v11844 = (1023u & v11785);
        uint v11845 = (v11839 | v11837);
        uint v11846 = (v11845 | v11836);
        uint v11847 = (v72 << 1u);
        uint v11848 = (v11847 + v72);
        uint v11849 = (v11834 | v11842);
        uint v11850 = (v11849 | v11843);
        uint v11851 = (v11840 | v11835);
        uint v11852 = (v11851 | v11844);
        uint v11853 = (2u + v11848);
        uint v11854 = (1u + v11848);
        float v11855 = asfloat(v11850);
        heap_rwbuf(v11823)[v11848] = float4(v11855, v11855, v11855, v11855);
        float v11856 = asfloat(v11852);
        heap_rwbuf(v11823)[v11854] = float4(v11856, v11856, v11856, v11856);
        float v11857 = asfloat(v11846);
        heap_rwbuf(v11823)[v11853] = float4(v11857, v11857, v11857, v11857);
        float v11858 = asfloat(v11784);
        heap_rwbuf(v11830)[v72] = float4(v11858, v11858, v11858, v11858);
        v11860 = v11783;
        _pc = 11859u;
    }
    if (_pc == 11859u) {
        v11861 = (65535u != v11860);
        if (v11861) {
            _pc = 11863u;
        } else {
            _pc = 11872u;
        }
    }
    if (_pc == 11863u) {
        uint v11869 = (v59 << 7u);
        uint v11870 = (v11869 + v58);
        float v11871 = asfloat(v11860);
        heap_rwbuf(v11866)[v11870] = float4(v11871, v11871, v11871, v11871);
        _pc = 11872u;
    }
    if (_pc == 11872u) {
        v11878 = 0u;
        v11879 = 1u;
        _pc = 11877u;
    }
    if (_pc == 11877u) {
        while (true) {
            bool v11880 = (0u != v11879);
            if (v11880) {
                _pc = 11887u;
            } else {
                v11937 = 0u;
                _pc = 11936u;
            }
            if (_pc == 11887u) {
                v11888 = WaveReadLaneFirst(v11860);
                _pc = 11889u;
            }
            if (_pc == 11889u) {
                v11891 = (v11888 == v11860);
                bool v11892 = (v11891 != true);
                bool v11893 = (v11861 ? v11892 : true);
                if (v11893) {
                    _pc = 11933u;
                } else {
                    _pc = 11894u;
                }
            }
            if (_pc == 11894u) {
                v11895 = (v11861 && v11891);
                v11896 = (v11895 ? 1u : 0u);
                _pc = 11906u;
            }
            if (_pc == 11906u) {
                v11907 = WaveActiveSum(v11896);
                _pc = 11908u;
            }
            if (_pc == 11908u) {
                uint v11910 = WaveGetLaneIndex();
                uint v11911 = (v11910 & 31u);
                uint v11912 = (v11911 & 31u);
                uint v11913 = (1u << v11912);
                uint v11914 = (v11913 - 1u);
                bool v11915 = (v11911 >= 32u);
                uint v11916 = (v11915 ? 4294967295u : v11914);
                uint v11917 = countbits(v11916);
                uint4 v11918 = WaveActiveBallot(v11895);
                uint v11919 = v11918.x;
                uint v11920 = v11918.y;
                uint v11922 = (true ? v11919 : v11920);
                uint v11923 = firstbitlow(v11922);
                bool v11924 = (v11923 == v11917);
                if (v11924) {
                    _pc = 11926u;
                } else {
                    _pc = 11933u;
                }
            }
            if (_pc == 11926u) {
                uint v11927 = (v11888 * 4u);
                uint v11931 = 0u;
                heap_rwbab(v11928).InterlockedAdd(v11927, v11907, v11931);
                _pc = 11933u;
            }
            if (_pc == 11933u) {
                uint v11934 = (v11891 ? 1u : 0u);
                v11935 = (1u ^ v11934);
                v11937 = v11935;
                _pc = 11936u;
            }
            if (_pc == 11936u) {
                bool v11938 = (0u != v11937);
                uint4 v11939 = WaveActiveBallot(v11938);
                uint v11940 = v11939.x;
                uint v11941 = v11939.y;
                uint v11944 = (true ? v11940 : v11941);
                uint v11945 = countbits(v11944);
                bool v11946 = (v11945 != 0u);
                v11947 = (v11878 + 1u);
                bool v11948 = (v11947 < 4096u);
                bool v11949 = (v11946 && v11948);
                if (v11949) {
                    v11878 = v11947;
                    v11879 = v11937;
                    _pc = 11877u; continue;
                } else {
                    return;
                }
            }
            break;
        }
    }
}
