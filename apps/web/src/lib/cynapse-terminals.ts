/** How cynapse could look in a terminal on DNA. Proposals: none of these screens is built. */
import { frame } from './terminal'

interface Shown {
	caption: string
	lines: string[]
}

export const terminals: Record<string, Shown> = {
	register: {
		caption: 'A runtime registers a session twice, and gets one address',
		lines: [
			'[[dim:$]] cynapse participant register --key unit/41 --name worker-1',
			'[[good:registered]]  worker-1  7f3k9m2q/2041',
			'[[dim:$]] cynapse participant register --key unit/41 --name worker-1',
			'[[good:there already]]  worker-1  7f3k9m2q/2041',
			'[[dim:$]] cynapse participant rename worker-1 payments',
			'[[good:renamed]]  payments  [[dim:worker-1 still leads here]]',
		],
	},
	report: {
		caption: 'A worker reports where the issue is discussed',
		lines: [
			'[[dim:$]] cynapse --as worker-1 entry append github:acme/shop#7 "Card payments pass."',
			'[[good:recorded]]  Card payments#12   14:01   [[dim:issue 7 stays in GitHub]]',
		],
	},
	open: {
		caption: 'A worker leaves a question and stops. The next one finds the answer',
		lines: [
			'[[dim:$]] cynapse --as worker-1 ask council "Refund in full, or in part?" --in github:acme/shop#7',
			'[[warn:open]]      Card payments#13   waits for council',
			'',
			'[[dim:$]] cynapse --as worker-3 open --in github:acme/shop#7',
			'[[good:answered]]  Card payments#13   council, 14:06: In full.',
			'[[dim:Nothing else is open here.]]',
		],
	},
	send: {
		caption: 'A name that two participants have is refused, with both to choose from',
		lines: [
			'[[dim:$]] cynapse --as captain entry send reviewer "Please look at #9."',
			'[[bad:not sent]]  2 participants are called reviewer:',
			'  [[key:shop/reviewer]]   agent   last wrote 3 minutes ago',
			'  [[key:docs/reviewer]]   agent   last wrote 2 days ago',
			'[[dim:$]] cynapse --as captain entry send shop/reviewer "Please look at #9."',
			'[[good:sent]]  shop/reviewer#31',
		],
	},
	changes: {
		caption: 'What a runtime sees while it waits, and which session it wakes',
		lines: [
			'[[dim:$]] cynapse changes --follow',
			'14:02:11  captain    posted    [[key:github:acme/shop#7]]   to worker-1   [[good:wakes unit/41]]',
			'14:02:40  worker-1   claimed   [[key:service/test-db]]      until 14:10',
			'14:03:05  reviewer   decided   [[key:github:acme/shop#7]]   to nobody     [[dim:wakes nobody]]',
			'[[dim:waiting]]',
		],
	},
	wait: {
		caption: 'A captain waits, and the reply comes in another channel',
		lines: [
			'[[dim:$]] cynapse --as captain entry wait github:acme/shop#7/12 --timeout 600',
			'[[dim:waiting for an answer to "Shall we ship?"]]',
			'[[good:answered after 48 s]], in [[key:release-1.4]]:',
			'  [[bold:reviewer]]  14:03  Yes, ship.',
		],
	},
	resolve: {
		caption: 'The old and the new name of a repository lead to one channel',
		lines: [
			'[[dim:$]] cynapse channel resolve github:acme/shop',
			'acme/store  7f3k9m2q/1010   [[dim:renamed on 2026-12-20, was acme/shop]]',
			'[[dim:$]] cynapse channel resolve github:acme/store',
			'acme/store  7f3k9m2q/1010',
		],
	},
	claim: {
		caption: 'The first claim holds. The second is told who has it, and until when',
		lines: [
			'[[dim:$]] cynapse --as worker-1 claim service/test-db --for 8m',
			'[[good:yours]]  service/test-db  until 14:10',
			'',
			'[[dim:$]] cynapse --as worker-2 claim service/test-db --for 10m',
			'[[bad:taken]]  service/test-db  by worker-1 until 14:10',
			'[[dim:Add --wait to take it as soon as it is free.]]',
		],
	},
	import: {
		caption: 'Older messages come in with the time they were sent',
		lines: [
			'[[dim:$]] cynapse import ~/.agents/cyberlegion/mail',
			'reading    [[good:████████████████████]]  1,204 messages in 88 threads',
			'bringing in  1,198   [[dim:there already  6]]',
			'[[good:done]]  Sent between 2026-09-02 and 2026-12-19. Recorded today.',
		],
	},
	inbox: {
		caption: 'A terminal inbox: what waits, and the selected message',
		lines: frame(
			[
				{
					title: 'Waiting for worker-1',
					width: 33,
					lines: [
						'[[warn:ANSWER OR ACT]]',
						'[[pick:> 14:02 captain   Card payments  ]]',
						'  13:40 council   Refunds',
						'',
						'[[key:NEW]]',
						'  14:05 reviewer  Card payments',
						'  11:20 captain   Release 1.4',
						'',
						'[[dim:2 to act on, 2 new, 5 dealt with]]',
					],
				},
				{
					title: 'Card payments  github:acme/shop#7',
					width: 49,
					lines: [
						'[[bold:captain]]  14:02  [[good:direction]]',
						'Move the refund test to the test database, and',
						'tell me when it passes.',
						'',
						'[[dim:answers]] worker-1  13:58',
						'[[dim:  "The refund test needs a real card."]]',
						'',
						'[[dim:claimed]] service/test-db  worker-1  [[warn:6 min left]]',
					],
				},
			],
			'[[key:j k]] move   [[key:r]] reply   [[key:d]] dealt with   [[key:c]] claim   [[key:b]] branch   [[key:t]] as of   [[key:/]] find',
		),
	},
	handled: {
		caption: 'A message that a helper dealt with first',
		lines: [
			'[[dim:$]] cynapse --as worker-1 handled worker-1#18',
			'[[good:dealt with]]   1 left in your inbox',
			'[[dim:$]] cynapse --as helper handled worker-1#18',
			'[[bad:already]]   worker-1 did, at 14:06',
		],
	},
	brief: {
		caption: 'The briefing of one channel, now and as of yesterday',
		lines: [
			'[[dim:$]] cynapse channel show github:acme/shop#7',
			'[[bold:Card payments]]   open   about [[key:github:acme/shop#7]]',
			'  takes part   captain, worker-1, shop/reviewer, council',
			'  open         [[warn:Refund in full, or in part?]]  waits for council since 13:40',
			'  decided      We charge at shipping.  [[dim:captain, 11:32, because of #9]]',
			'  claimed      service/test-db by worker-1 until 14:10',
			'  last         14:02 captain: Move the refund test to the test database…',
			'',
			'[[dim:$]] cynapse channel show github:acme/shop#7 --as-of yesterday | head -1',
			'[[bold:Card payments]]   [[bad:blocked]]   about [[key:github:acme/shop#7]]',
		],
	},
	branch: {
		caption: 'A side thread opens under the message it starts from',
		lines: frame(
			[
				{
					title: 'Card payments',
					width: 85,
					lines: [
						'  #8   worker-1   10:58   When do we charge the card?',
						'  #9   reviewer   11:04   The bank holds money for 7 days.',
						'       └─ [[key:When to charge]]   3 messages, [[good:settled]]',
						'          │  worker-1   11:10   Charge at the order: it is simple.',
						'          │  reviewer   11:14   Then we refund whatever ships late. At shipping.',
						'          │  worker-1   11:20   Agreed.',
						'  #10  captain    11:32   [[good:decision]]   We charge at shipping.   [[dim:answers #9]]',
					],
				},
			],
			'[[key:enter]] open or close the side thread   [[key:p]] what led to this   [[key:q]] back',
		),
	},
	follow: {
		caption: 'An observer follows one worker. The worker sees no difference',
		lines: [
			'[[dim:$]] cynapse watch worker-1',
			'14:02:40  claimed    service/test-db until 14:10',
			'14:06:12  posted     Card payments: "The refund test passes."',
			'14:06:13  dealt with worker-1#18',
			'14:06:14  let go of  service/test-db',
			'[[dim:Following. Nothing here is marked as read.]]',
		],
	},
	members: {
		caption: 'Who takes part now, and who did when something was said',
		lines: [
			'[[dim:$]] cynapse --as captain member add shop/reviewer --in github:acme/shop#7',
			'[[good:joined]]  shop/reviewer   [[dim:can read all 12 messages from before]]',
			'[[dim:$]] cynapse member list --in github:acme/shop#7',
			'captain, worker-1, council',
			'[[dim:$]] cynapse member list --in github:acme/shop#7 --as-of "#9"',
			'captain, worker-1, council, shop/reviewer   [[dim:left at 11:40]]',
		],
	},
	seen: {
		caption: 'Read, dealt with and answered are three things',
		lines: [
			'[[dim:$]] cynapse --as captain entry show release-1.4#22 --seen',
			'[[bold:captain]]  14:20  Stop the release.',
			'  worker-1   [[good:read]] 14:20   [[good:dealt with]] 14:21',
			'  worker-2   [[warn:not read]]    [[dim:last here 13:55]]',
		],
	},
	check: {
		caption: 'A check and a copy, from the command line',
		lines: [
			'[[dim:$]] cynapse check',
			'[[good:whole]]   412,806 datums, checked in 0.4 s',
			'[[dim:$]] cynapse copy /mnt/backup/monday.dna',
			'[[good:copied]]  everything up to 14:20:07',
		],
	},
}
