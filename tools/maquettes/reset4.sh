#!/bin/sh
# Sites neufs pour audit4.mjs : Vitrine (pont 8174) et Blog (pont 8192).
R=/home/claude/revel/target/release/revel
mkdir -p /tmp/e2e && cd /tmp/e2e
for p in 8174 8192; do pkill -f "port $p --bridge" ; done
rm -rf mq blogmq
$R new mq --template showcase --name Atelier >/dev/null
$R new blogmq --template blog --name Carnet >/dev/null
nohup $R canvas-serve mq --port 8174 --bridge > pont-mq.log 2>&1 &
nohup $R canvas-serve blogmq --port 8192 --bridge > pont-blogmq.log 2>&1 &
sleep 2
