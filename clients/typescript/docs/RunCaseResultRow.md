
# RunCaseResultRow

One case row in a run report (paginated).

## Properties

Name | Type
------------ | -------------
`assignee` | string
`attachment_count` | number
`attachments` | [Array&lt;RunResultAttachment&gt;](RunResultAttachment.md)
`case_id` | string
`case_key` | string
`case_title` | string
`comment` | string
`comparison` | string
`defect_count` | number
`defects` | [Array&lt;RunResultDefect&gt;](RunResultDefect.md)
`duration_ms` | number
`executed_by_name` | string
`folder_path` | string
`previous_status` | string
`priority` | string
`result_id` | string
`run_item_id` | string
`status` | string
`suite_id` | string

## Example

```typescript
import type { RunCaseResultRow } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "assignee": null,
  "attachment_count": null,
  "attachments": null,
  "case_id": null,
  "case_key": null,
  "case_title": null,
  "comment": null,
  "comparison": null,
  "defect_count": null,
  "defects": null,
  "duration_ms": null,
  "executed_by_name": null,
  "folder_path": null,
  "previous_status": null,
  "priority": null,
  "result_id": null,
  "run_item_id": null,
  "status": null,
  "suite_id": null,
} satisfies RunCaseResultRow

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RunCaseResultRow
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


