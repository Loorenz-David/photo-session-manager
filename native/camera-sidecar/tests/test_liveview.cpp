#include <chrono>
#include <thread>
#include <mutex>
#include <vector>
#include "mini_test.hpp"
#include "crlab/liveview.hpp"

using namespace crlab;
using namespace std::chrono_literals;

TEST_CASE("lv5_c11a_wide_is_not_movable") { CHECK(!focus_area_movable(1,true,true)); }
TEST_CASE("lv5_c11b_zone_is_not_movable") { CHECK(!focus_area_movable(2,true,true)); }
TEST_CASE("lv5_c11c_center_is_not_movable") { CHECK(!focus_area_movable(3,true,true)); }
TEST_CASE("lv5_c11d_flexible_spot_sizes_are_movable") { for (int64_t n=4;n<=8;++n) CHECK(focus_area_movable(n,true,true)); }
TEST_CASE("lv5_c11e_tracking_wide_zone_center_are_not_movable") { for (int64_t n=0x11;n<=0x13;++n) CHECK(!focus_area_movable(n,true,true)); }
TEST_CASE("lv5_c11f_tracking_flexible_spots_are_movable") { for (int64_t n=0x14;n<=0x18;++n) CHECK(focus_area_movable(n,true,true)); }
TEST_CASE("lv5_c11g_extra_flexible_spot_sizes_are_movable") {
  for (int64_t n=0x19;n<=0x1d;++n) CHECK(focus_area_movable(n,true,true));
  for (int64_t n=0x23;n<=0x27;++n) CHECK(focus_area_movable(n,true,true));
}
TEST_CASE("lv5_c11h_unknown_is_not_movable") { CHECK(!focus_area_movable(0,true,true)); }
TEST_CASE("lv5_c11i_unwritable_position_is_not_movable") { CHECK(!focus_area_movable(4,true,false)); }
TEST_CASE("lv5_c11j_missing_area_uses_the_position_writable_rule") {
  CHECK(focus_area_movable(-1,false,true)); CHECK(!focus_area_movable(-1,false,false));
}

TEST_CASE("lv1_c1a_first_frame_paced") {
  LivePacer p; p.reset(1); auto r=p.on_pull(PullKind::Ok,7,{1},0,1000);
  CHECK(r.forward); CHECK_EQ(r.next_ms,1030);
}
TEST_CASE("lv1_c1b_numbered_repeat") {
  LivePacer p; p.reset(1); p.on_pull(PullKind::Ok,7,{1},0,1000);
  auto r=p.on_pull(PullKind::Ok,7,{2},0,1031);
  CHECK(!r.forward); CHECK_EQ(p.repeats(),1u); CHECK_EQ(r.next_ms,1036);
}
TEST_CASE("lv1_c1c_unnumbered_changed") {
  LivePacer p; p.reset(1); CHECK(p.on_pull(PullKind::Ok,0,{'A','B'},0,10).forward);
  CHECK(p.on_pull(PullKind::Ok,0,{'A','C'},0,20).forward);
}
TEST_CASE("lv1_c1d_unnumbered_repeat") {
  LivePacer p; p.reset(1); p.on_pull(PullKind::Ok,0,{'A','B'},0,10);
  auto r=p.on_pull(PullKind::Ok,0,{'A','B'},0,20); CHECK(!r.forward); CHECK_EQ(r.next_ms,25);
}
TEST_CASE("lv1_c1e_not_updated") {
  LivePacer p; p.reset(1); auto r=p.on_pull(PullKind::NotUpdated,0,{},0,10);
  CHECK(!r.forward); CHECK_EQ(r.next_ms,15); CHECK_EQ(p.errors(),0u);
}
TEST_CASE("lv1_c1f_empty_first_pull") {
  LivePacer p; p.reset(1); auto r=p.on_pull(PullKind::Error,0,{},0,10);
  CHECK(!r.forward); CHECK_EQ(r.next_ms,30); CHECK_EQ(p.errors(),0u);
}
TEST_CASE("lv1_c1g_sdk_error") {
  LivePacer p; p.reset(1); auto r=p.on_pull(PullKind::Error,0,{},0x8000,10);
  CHECK(!r.forward); CHECK_EQ(r.next_ms,30); CHECK_EQ(p.errors(),1u);
}
TEST_CASE("lv1_c1h_median_clamp") {
  LivePacer p; p.reset(1); int64_t t=0; PaceResult r;
  for (uint32_t i=1;i<=17;++i) { t+=50; r=p.on_pull(PullKind::Ok,i,{1},0,t); }
  CHECK_EQ(r.next_ms,t+40);
  for (uint32_t i=18;i<=34;++i) { t+=300; r=p.on_pull(PullKind::Ok,i,{1},0,t); }
  CHECK_EQ(r.next_ms,t+190);
}
TEST_CASE("lv1_c2a_epoch_reset") {
  LivePacer p; p.reset(1); p.on_pull(PullKind::Ok,900,{1},0,1); p.reset(2);
  CHECK(p.on_pull(PullKind::Ok,1,{1},0,2).forward);
}
TEST_CASE("lv1_c3a_record_bytes") {
  FrameRecord r; r.epoch=2; r.frame_no=7; r.width=1024; r.height=680; r.jpeg={1,2,3,4,5};
  std::vector<uint8_t> expected={'P','S','L','V',1,1,0,0,2,0,0,0,7,0,0,0,0,4,0xa8,2,5,0,0,0,1,2,3,4,5};
  CHECK_EQ(r.encode(),expected);
}
TEST_CASE("lv1_c3b_record_size_bounds") {
  FrameRecord r; CHECK(r.encode().empty()); r.jpeg.resize(4194305); CHECK(r.encode().empty());
}
TEST_CASE("lv1_c3c_jpeg_dimensions") {
  std::vector<uint8_t> jpeg={0xff,0xd8,0xff,0xc0,0,11,8,1,0xa8,2,0x80,3,1,0x11,0,2,0x11,0,3,0x11,0,0xff,0xd9};
  CHECK_EQ(FrameRecord::jpeg_size(jpeg),std::make_pair(uint16_t(640),uint16_t(424)));
  CHECK_EQ(FrameRecord::jpeg_size(std::vector<uint8_t>(10,7)),std::make_pair(uint16_t(0),uint16_t(0)));
}
TEST_CASE("lv1_c4a_latest_slot") {
  LatestSlot<int> s; s.put(1); s.put(2); CHECK_EQ(s.take(0ms),std::optional<int>(2)); CHECK(!s.take(0ms));
}
TEST_CASE("lv1_c4b_slow_consumer") {
  LatestSlot<int> s; s.put(1); auto held=s.take(0ms); CHECK_EQ(held,std::optional<int>(1));
  auto start=std::chrono::steady_clock::now(); s.put(2); s.put(3); s.put(4);
  CHECK(std::chrono::steady_clock::now()-start < 50ms); CHECK_EQ(s.take(0ms),std::optional<int>(4));
}
TEST_CASE("lv1_c5a_focus_supersedes_waiting") {
  FocusQueue q; q.push({1,1,true,"B"}); auto old=q.push({2,2,true,"C"});
  CHECK(old); CHECK_EQ(old->cmd_id,"B"); CHECK_EQ(q.take(0ms)->cmd_id,"C");
}
TEST_CASE("lv1_c5b_focus_parse") {
  CHECK(!parse_focus_point("640","10",true,"k")); CHECK(!parse_focus_point("","10",true,"k"));
  auto j=parse_focus_point("320","240",true,"k"); CHECK(j); CHECK_EQ(j->x,320); CHECK_EQ(j->y,240);
  CHECK(j->af); CHECK_EQ(j->cmd_id,"k");
}
TEST_CASE("lv1_c5c_action_lock") {
  ActionLock action; std::vector<int> order; auto start=std::chrono::steady_clock::now();
  std::thread focus([&]{ action.lock_focus(); order.push_back(1); std::this_thread::sleep_for(200ms); order.push_back(2); action.unlock(); });
  std::this_thread::sleep_for(50ms);
  std::thread capture([&]{ action.lock_capture(); order.push_back(3); std::this_thread::sleep_for(40ms); order.push_back(4); action.unlock(); });
  std::this_thread::sleep_for(20ms);
  std::thread focus2([&]{ action.lock_focus(); order.push_back(5); action.unlock(); });
  focus.join(); capture.join(); focus2.join();
  CHECK_EQ(order.front(),1); CHECK_EQ(order[1],2); CHECK_EQ(order.size(),5u);
  // The main-loop capture has priority over a focus queued while it is waiting.
  CHECK_EQ(order[2],3); CHECK_EQ(order[3],4); CHECK_EQ(order[4],5);
  CHECK(std::chrono::steady_clock::now()-start >= 200ms);
}

// CR5·C1 — LiveStats, the sidecar's window (LM1). The NotUpdated pull carries the SDK's
// CrWarning_Frame_NotUpdated code; any value works, it is never an error code.
static const uint32_t kNotUpdated=0x00020004;
static void feed_c1a(LiveStats& s) {
  s.on_pull(PullKind::Ok,0,400,true,7,1000,0);
  s.on_pull(PullKind::Ok,0,200,false,7,1000,25);
  s.on_pull(PullKind::Ok,0,600,true,8,3000,50);
  s.on_pull(PullKind::NotUpdated,kNotUpdated,100,false,0,0,75);
  s.on_pull(PullKind::Error,0,100,false,0,0,100);
  s.on_pull(PullKind::Error,0x8000,2000,false,0,0,125);
  s.on_pull(PullKind::Error,0x8000,800,false,0,0,150);
  s.on_pull(PullKind::Error,0x8207,600,false,0,0,175);
}
TEST_CASE("cr5_c1a_window_counts_codes_times_and_bytes") {
  LiveStats s; s.reset(1,0); feed_c1a(s);
  CHECK(!s.due(9999)); CHECK(s.due(10000));
  CHECK_EQ(s.window(10000,false).encode_object(),std::string(
    "{\"window_ms\":10000,\"pulls\":8,\"new_frames\":2,\"same_frames\":1,\"not_updated\":1,\"empty\":1,"
    "\"failed\":3,\"error_codes\":\"0x00008000:2,0x00008207:1\",\"pull_ms_avg\":0.6,\"pull_ms_max\":2.0,"
    "\"jpeg_bytes_avg\":2000,\"jpeg_bytes_max\":3000,\"frame_gaps\":0,\"new_gap_ms_max\":50.0,\"new_gaps_400\":0,"
    "\"final\":false}"));
}
static std::string field(const Fields& f,const std::string& key) {
  for (const auto& kv:f.items()) if (kv.first==key) return kv.second;
  return "<absent>";
}
TEST_CASE("cr5_c1b_frame_gaps_and_epoch_reset") {
  LiveStats s; s.reset(1,0);
  int64_t at=0;
  for (uint32_t n:{7u,8u,11u,0u,12u}) s.on_pull(PullKind::Ok,0,100,true,n,500,at+=50);
  CHECK_EQ(field(s.window(10000,false),"frame_gaps"),std::string("2"));
  s.reset(2,10000); s.on_pull(PullKind::Ok,0,100,true,3,500,10050);
  CHECK_EQ(field(s.window(20000,false),"frame_gaps"),std::string("0"));
}
TEST_CASE("cr5_c1c_window_restarts_and_final_keeps_the_partial_window") {
  LiveStats s; s.reset(1,0); feed_c1a(s); s.window(10000,false);
  s.on_pull(PullKind::Ok,0,300,false,8,3000,12000);
  CHECK_EQ(s.window(12500,true).encode_object(),std::string(
    "{\"window_ms\":2500,\"pulls\":1,\"new_frames\":0,\"same_frames\":1,\"not_updated\":0,\"empty\":0,"
    "\"failed\":0,\"error_codes\":\"-\",\"pull_ms_avg\":0.3,\"pull_ms_max\":0.3,"
    "\"jpeg_bytes_avg\":0,\"jpeg_bytes_max\":0,\"frame_gaps\":0,\"new_gap_ms_max\":\"-\",\"new_gaps_400\":0,"
    "\"final\":true}"));
  auto third=s.window(20000,false);
  CHECK_EQ(field(third,"pulls"),std::string("0"));
  CHECK_EQ(field(third,"pull_ms_avg"),std::string("0.0"));
  CHECK_EQ(field(third,"pull_ms_max"),std::string("0.0"));
  CHECK_EQ(field(third,"final"),std::string("false"));
}
TEST_CASE("cr5_c1d_frame_size_only_on_change") {
  LiveStats s; s.reset(1,0);
  CHECK(s.size_changed(1024,680)); CHECK(!s.size_changed(1024,680));
  CHECK(s.size_changed(640,424)); CHECK(!s.size_changed(640,424));
  s.reset(2,0); CHECK(s.size_changed(640,424));
}

// CR12·C15 — DF4: the longest gap between new frames and the gaps ≥ 400 ms, per window.
TEST_CASE("cr12_c15a_new_frame_gaps_per_window") {
  LiveStats s; s.reset(1,0);
  uint32_t n=0;
  for (int64_t at:{0,100,200,700,800,1300}) s.on_pull(PullKind::Ok,0,100,true,++n,500,at);
  Fields w=s.window(10000,false);
  CHECK_EQ(field(w,"new_gap_ms_max"),std::string("500.0"));
  CHECK_EQ(field(w,"new_gaps_400"),std::string("2"));
  LiveStats one; one.reset(1,0);
  one.on_pull(PullKind::Ok,0,100,true,1,500,0);
  one.on_pull(PullKind::Ok,0,100,false,1,500,300);
  Fields single=one.window(10000,false);
  CHECK_EQ(field(single,"new_gap_ms_max"),std::string("\"-\""));
  CHECK_EQ(field(single,"new_gaps_400"),std::string("0"));
}

// CR6·C7 — stats_event_fields, the helper's whole `liveview.stats` event (LM1a).
static LivePacer pacer_c7() {
  LivePacer p; p.reset(1);
  std::vector<uint8_t> jpeg(1000,0x11);
  p.on_pull(PullKind::Ok,7,jpeg,0,0);
  p.on_pull(PullKind::Ok,7,jpeg,0,50);
  p.on_pull(PullKind::Ok,8,jpeg,0,100);
  return p;
}
static std::string cumulative_c7(const LivePacer& p) {
  return "{\"epoch\":1,\"frames\":"+std::to_string(p.frames())+",\"repeats\":"+std::to_string(p.repeats())
       +",\"errors\":"+std::to_string(p.errors())+","+Fields().dbl("fps",20.0).encode_object().substr(1,std::string::npos);
}
TEST_CASE("cr6_c7a_the_stats_event_carries_the_cumulative_counts_and_every_window_field") {
  LivePacer p=pacer_c7();
  CHECK_EQ(p.frames(),2u); CHECK_EQ(p.repeats(),1u); CHECK_EQ(p.errors(),0u);
  LiveStats s; s.reset(1,0); feed_c1a(s);
  Fields window=s.window(10000,false);
  std::string head=cumulative_c7(p);
  head.pop_back();  // the closing brace: the window's fields follow
  CHECK_EQ(stats_event_fields(1,p,20.0,window).encode_object(),head+std::string(
    ",\"window_ms\":10000,\"pulls\":8,\"new_frames\":2,\"same_frames\":1,\"not_updated\":1,\"empty\":1,"
    "\"failed\":3,\"error_codes\":\"0x00008000:2,0x00008207:1\",\"pull_ms_avg\":0.6,\"pull_ms_max\":2.0,"
    "\"jpeg_bytes_avg\":2000,\"jpeg_bytes_max\":3000,\"frame_gaps\":0,\"new_gap_ms_max\":50.0,\"new_gaps_400\":0,"
    "\"final\":false}"));
}
TEST_CASE("cr6_c7b_the_final_line_goes_through_the_same_function") {
  LivePacer p=pacer_c7();
  LiveStats s; s.reset(1,0); feed_c1a(s); s.window(10000,false);
  s.on_pull(PullKind::Ok,0,300,false,8,3000,12000);
  Fields window=s.window(12500,true);
  Fields event=stats_event_fields(1,p,20.0,window);
  CHECK_EQ(field(event,"window_ms"),std::string("2500"));
  CHECK_EQ(field(event,"pulls"),std::string("1"));
  CHECK_EQ(field(event,"same_frames"),std::string("1"));
  CHECK_EQ(field(event,"error_codes"),std::string("\"-\""));
  CHECK_EQ(field(event,"final"),std::string("true"));
  for (const char* key:{"epoch","frames","repeats","errors","fps"}) CHECK(field(event,key)!="<absent>");
}

int main() { return mt_run_all(); }
