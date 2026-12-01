
# UpdateCase


## Properties

Name | Type
------------ | -------------
`automation_id` | string
`change_summary` | string
`clear_suite` | boolean
`description` | string
`expected_version` | number
`external_key` | string
`precondition` | string
`priority` | string
`sort_order` | number
`status` | string
`steps` | [Array&lt;CreateStep&gt;](CreateStep.md)
`suite_id` | string
`tag_ids` | Array&lt;string&gt;
`tag_names` | Array&lt;string&gt;
`title` | string

## Example

```typescript
import type { UpdateCase } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "automation_id": null,
  "change_summary": null,
  "clear_suite": null,
  "description": null,
  "expected_version": null,
  "external_key": null,
  "precondition": null,
  "priority": null,
  "sort_order": null,
  "status": null,
  "steps": null,
  "suite_id": null,
  "tag_ids": null,
  "tag_names": null,
  "title": null,
} satisfies UpdateCase

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateCase
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


