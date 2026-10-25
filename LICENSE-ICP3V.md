# ICP3V License

Version 1.0

Copyright © 3V Interactive LTD

This is a source-available license. You may use, change and build products with
the Software. Replicated production use is permitted on ICP Mainnet under
Sections 3 and 4. Development and testing may run on any network. Clients and
servers outside replicated execution may use it in production. Section 5
covers source sharing for distributed or production modifications.

## 1. Definitions

**"Licensor"** means 3V Interactive LTD.

**"Software"** means the material the Licensor makes available under this
License, in source or compiled form, including any copy, translation or
compiled output of it.

**"Modification"** means any change to the Software or any work derived from
it, other than an Independent Application.

**"Independent Application"** means software you write that uses the Software
through its public interfaces, such as its APIs, macros, schemas and generated
bindings, without copying or changing the Software's own code. Linking or
compiling the Software into the same binary or WebAssembly module does not, by
itself, stop software from being an Independent Application.

**"ICP Mainnet"** means the public Internet Computer network governed by its
Network Nervous System and funded by native ICP, as it is upgraded over time,
including its Cloud Engines. Any fork, copy, or private, sovereign, permissioned
or other separate network is not ICP Mainnet, even if it runs the same protocol,
copies its state or burns ICP.

**"Cloud Engine"** means a subnet or set of nodes of ICP Mainnet that is
dedicated to, or rented by, a particular customer or operator, under any name.

**"Replicated Execution"** means running the Software, or holding state it
manages, as part of a blockchain, distributed ledger, smart-contract platform or
other network whose nodes execute or agree on the same computation or state,
whatever the number of nodes or operators. It includes running the Software as a
validator, sequencer, prover, oracle or other component that such a network
relies on to execute its transactions or establish its state.

**"Non-Replicated Environment"** means any environment that is not Replicated
Execution, such as a browser, wallet, mobile or desktop application,
command-line tool, or a server or cloud service run outside such a network.

**"Production Use"** means use that serves real users, holds real value or runs
real operational workloads, whether or not anyone pays for it. Development,
testing, research, audits and benchmarks are not Production Use.

## 2. License grant

Subject to the conditions in this License, the Licensor grants you a worldwide,
non-exclusive, royalty-free copyright license to use, copy, modify, compile and
distribute the Software, and to develop and commercially exploit Independent
Applications built with it. No license fee or revenue share is owed to the
Licensor for use that complies with this License.

The conditions in Sections 3 to 6 are conditions of this grant. Use that does
not meet them is not licensed.

## 3. Where the Software may run

**3.1 Non-Replicated Environments.** You may run the Software in any
Non-Replicated Environment, including for Production Use. Section 4 does not
apply there.

**3.2 Replicated Execution.** Production Use in Replicated Execution is
permitted only on ICP Mainnet, subject to Section 4. It is not permitted on any
other network, including other WebAssembly or smart-contract chains, forks of
the Internet Computer, and private, sovereign or permissioned Internet Computer
networks.

**3.3 Development and testing.** You may run the Software anywhere, including
local replicas, emulators, test networks and continuous integration, for
development, testing, research, audits and benchmarks that are not Production
Use. Such environments may use test cycles.

## 4. ICP burn

**4.1 ICP Mainnet.** Cycles or other resource credits used to pay for running
the Software on ICP Mainnet must originate from native ICP converted through
ICP Mainnet's standard conversion mechanism. Cycles obtained through ICP
Mainnet's standard channels meet this condition. No additional burn is required
for ordinary use.

**4.2 Cloud Engines.** For each billing period in which the Software runs in
Production Use on a Cloud Engine, or is used to provision or operate a Cloud
Engine in production, native ICP worth at least twenty percent (20%) of that
engine's undiscounted price for the period must be irreversibly destroyed on ICP
Mainnet and attributed to that engine and period.

The undiscounted price is the generally available public price for the same
engine configuration and term. It is reduced only by discounts that are
published and available to every customer on the same terms. Subsidies,
credits, rebates and other customer-specific discounts do not reduce it. ICP is
valued at the time of the burn. A burn made by the engine's fee mechanism, a
provider or a sponsor counts. The same burn may not be counted twice.

**4.3 Proof.** Whoever runs or operates the Cloud Engine must keep records
showing compliance with Section 4.2, including the engine identifier, billing
period, price basis and ICP burn transaction references, for three years after
the period. These records must be provided to the Licensor within thirty days
of a reasonable written request. Use for which the burn cannot be shown is not
licensed.

## 5. Source sharing

**5.1 Modifications.** If you distribute a Modification, or use one in
Production Use in any environment, you must make its complete corresponding
source publicly available under this License. That includes everything needed
to build it. The source must be free of charge and available no later than the
first distribution or Production Use. Keep it available while the Modification
is distributed or in use, and for three years after.

**5.2 Independent Applications.** You do not have to publish an Independent
Application. Any Modification inside it remains subject to Section 5.1.

**5.3 Compiled copies.** If you distribute the Software in compiled form, you
must state where its exact corresponding source can be obtained.

## 6. Notices and third-party material

Copies of the Software must include this License and its copyright notices.
Modifications must be clearly marked as changed. Third-party material included
with the Software remains under its own license.

## 7. Licensor rights and contributions

**7.1 Licensor rights.** The Licensor keeps all rights in the Software. It may
use, modify, run, distribute and license the Software on any network and on any
terms. The conditions in Sections 3 to 5 do not apply to the Licensor.

**7.2 Contributions.** By contributing to the Software, or by distributing or
publishing a Modification under this License, you grant the Licensor a
perpetual, worldwide, non-exclusive, royalty-free, irrevocable, transferable
and sublicensable license to use, modify, distribute and relicense it on any
terms. You also grant the patent license in Section 8 to the Licensor without
the limits in Sections 3 to 5. You confirm that you have the right to grant
these licenses.

**7.3 Versions.** The Licensor may publish new versions of this License.
Material stays under the version it was released with, unless the Licensor
offers it under a later version.

## 8. Patents

Each contributor grants you a worldwide, non-exclusive, royalty-free patent
license under its patent claims that are necessarily infringed by its
contribution, alone or combined with the Software, for uses this License
permits.

If you start a patent claim alleging that the Software infringes a patent,
other than as a counterclaim, your patent licenses under this License end on
the date you start that claim.

## 9. No circumvention

These conditions apply according to what is actually done, not how it is
labeled. Using wrappers, proxies, relays, related entities, renaming,
translation, or splitting work across services or components does not avoid
them.

## 10. Termination

If you breach this License, your rights under it end automatically. If the
breach is your first, was not deliberate, and you fix it within thirty days of
learning of it, your rights are restored. Termination of your rights does not
affect people who received the Software from you and comply with this License.

## 11. Trademarks

This License grants no rights to the Licensor's names, logos or trademarks.
References to the Internet Computer, ICP and cycles describe technical and
economic conditions. They do not imply endorsement by any third party.

## 12. Disclaimer and limitation of liability

THE SOFTWARE IS PROVIDED "AS IS" AND "AS AVAILABLE", WITHOUT WARRANTIES
OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT.

TO THE MAXIMUM EXTENT PERMITTED BY LAW, NEITHER THE LICENSOR NOR ANY CONTRIBUTOR
IS LIABLE FOR ANY CLAIM, LOSS OR DAMAGE, DIRECT OR INDIRECT, ARISING FROM THE
SOFTWARE OR ITS USE, WHETHER IN CONTRACT, TORT OR OTHERWISE.
