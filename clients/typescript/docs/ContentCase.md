
# ContentCase


## Properties

Name | Type
------------ | -------------
`attachment_ids` | Array&lt;string&gt;
`automation_id` | string
`custom_fields` | [Array&lt;ContentFieldValue&gt;](ContentFieldValue.md)
`description` | string
`external_key` | string
`folder_path` | Array&lt;string&gt;
`key` | string
`precondition` | string
`priority` | string
`sort_order` | number
`status` | string
`steps` | [Array&lt;ContentStep&gt;](ContentStep.md)
`tags` | Array&lt;string&gt;
`title` | string
`version` | number
`versions` | [Array&lt;ContentCaseVersion&gt;](ContentCaseVersion.md)

## Example

```typescript
import type { ContentCase } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "attachment_ids": null,
  "automation_id": null,
  "custom_fields": null,
  "description": null,
  "external_key": null,
  "folder_path": null,
  "key": null,
  "precondition": null,
  "priority": null,
  "sort_order": null,
  "status": null,
  "steps": null,
  "tags": null,
  "title": null,
  "version": null,
  "versions": null,
} satisfies ContentCase

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ContentCase
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


