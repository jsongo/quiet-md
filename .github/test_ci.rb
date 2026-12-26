# Run with ruby .github/test_ci.rb. No requests or runner minutes.
require "json"
require "open3"
require "tmpdir"
require "yaml"

ci = YAML.load_file(File.join(__dir__, "workflows/ci.yml"))
contributors = YAML.load_file(File.join(__dir__, "workflows/contributors.yml"))
raise unless contributors.fetch(true).keys.sort == %w[schedule workflow_dispatch]
raise unless contributors[true]["schedule"] == [{"cron" => "23 4 * * *"}]
raise unless ci.fetch(true).keys.sort == %w[pull_request schedule workflow_dispatch]
raise unless ci[true]["schedule"] == [{"cron" => "0 7 * * *"}]
jobs = ci.fetch("jobs")
gate = jobs.fetch("gate").fetch("steps").first.fetch("run")
%w[check windows-build linux-build web-panel android-build].each do |job|
  raise job unless jobs[job]["needs"] == "gate" && jobs[job]["if"] == "needs.gate.outputs.full == 'true'"
end
mock = <<~'SH'
  gh() {
    case "$*" in
      run*) echo "$LAST" ;;
      *files*) echo "$PAGES" ;;
      *) echo "$CURRENT" ;;
    esac
  }
SH
def check(script, full, paths = [], options = {})
  rows = paths.map { |f| f.is_a?(Hash) ? f : {filename: f} }
  env = { "GITHUB_EVENT_NAME" => "pull_request", "GITHUB_SHA" => "abc", "PR" => "1",
          "HEAD_SHA" => "abc", "CURRENT" => "abc", "COUNT" => rows.length.to_s,
          "GITHUB_REPOSITORY" => "test/repo", "PAGES" => JSON.generate(rows.map { |r| [r] }),
          "GITHUB_OUTPUT" => "result" }.merge(options)
  Dir.mktmpdir do |dir|
    out, status = Open3.capture2e(env, "bash", "-eo", "pipefail", "-c", script, chdir: dir)
    raise "#{env} #{out}" unless status.success? && File.read("#{dir}/result").strip == "full=#{full}"
  end
end
script = mock + gate
check(script, false, %w[docs/image.png site/style.css README.md])
check(script, true, %w[README.md src/app.rs])
check(script, true, %w[skills/demo.md])
check(script, true, [{filename: "docs/file.md", previous_filename: "src/app.rs"}])
check(script, true, ["README.md"], "COUNT" => "2")
check(script, true, ["README.md"], "CURRENT" => "new")
check(script, true, ["README.md"], "PAGES" => "[]")
check(script, false, [], "GITHUB_EVENT_NAME" => "schedule", "LAST" => "abc")
check(script, true, [], "GITHUB_EVENT_NAME" => "schedule", "LAST" => "other")
check(script, true, [], "GITHUB_EVENT_NAME" => "workflow_dispatch")
puts "Quiet CI gate OK"
